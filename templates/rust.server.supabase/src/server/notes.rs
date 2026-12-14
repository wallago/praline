use std::{sync::Arc, time::Duration};

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use ureq::{
    Agent,
    tls::{Certificate, RootCerts, TlsConfig},
};

use crate::{config::supabase::SupabaseConfig, prelude::*};

/// How long one call to Supabase may take before it counts as failed.
const TIMEOUT: Duration = Duration::from_secs(30);

/// A row of `public.notes`, as `GET /notes` answers it.
#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Note {
    /// Row id.
    pub(crate) id: i64,
    /// What the note says.
    pub(crate) body: String,
}

/// Calls the project's REST API with its secret key, which bypasses row level
/// security: keep it on the server, never in the web app.
#[derive(Clone)]
pub(super) struct Supabase {
    /// HTTP client, shared by every request.
    agent: Agent,
    /// `<project URL>/rest/v1`.
    rest: String,
    /// Secret key, sent as `apikey`.
    key: Arc<str>,
}

impl std::fmt::Debug for Supabase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print the key.
        f.debug_struct("Supabase")
            .field("rest", &self.rest)
            .finish_non_exhaustive()
    }
}

impl Supabase {
    /// A client for the project `config` names. It connects on first use, so
    /// the server starts, and `/health` answers, while Supabase is down.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no secret key.
    pub(super) fn new(config: &SupabaseConfig) -> Result<Self> {
        Ok(Self::with_key(&config.url, &config.secret_key()?))
    }

    /// A client for the project at `url`, with its secret `key`.
    fn with_key(url: &str, key: &str) -> Self {
        let certs = rustls_native_certs::load_native_certs();
        for error in &certs.errors {
            tracing::warn!("Skipping a system certificate: {error}");
        }
        let roots: Vec<Certificate<'static>> = certs
            .certs
            .iter()
            .map(|der| Certificate::from_der(der.as_ref()).to_owned())
            .collect();
        // ring, not aws-lc-rs: aws-lc's OpenSSL licence isn't in deny.toml.
        #[expect(deprecated, reason = "ring has no post-quantum key exchange")]
        let provider = rustls::crypto::ring::default_provider();
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(provider))
            .root_certs(RootCerts::new_with_certs(&roots))
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build()
            .new_agent();
        Self {
            agent,
            rest: format!("{}/rest/v1", url.trim_end_matches('/')),
            key: key.into(),
        }
    }

    /// Every note, oldest first. The client blocks, so it runs off the async
    /// threads.
    async fn notes(&self) -> Result<Vec<Note>> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || this.notes_blocking())
            .await
            .map_err(|error| Error::Supabase(error.to_string()))?
    }

    /// [`Self::notes`], on the calling thread.
    fn notes_blocking(&self) -> Result<Vec<Note>> {
        let failed = |error: ureq::Error| Error::Supabase(error.to_string());
        let mut response = self
            .agent
            .get(format!(
                "{}/notes?select=id,body&order=created_at",
                self.rest
            ))
            .header("apikey", &*self.key)
            .call()
            .map_err(failed)?;
        let status = response.status();
        if !status.is_success() {
            let text = response.body_mut().read_to_string().unwrap_or_default();
            return Err(Error::Supabase(format!("{status}: {text}")));
        }
        response.body_mut().read_json().map_err(failed)
    }
}

/// `GET /notes`: 503 while Supabase can't answer.
async fn get_notes(
    State(supabase): State<Supabase>,
) -> std::result::Result<Json<Vec<Note>>, StatusCode> {
    supabase.notes().await.map(Json).map_err(|error| {
        tracing::error!("Listing notes failed: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// Routes reading the database.
pub(super) fn routes(supabase: Supabase) -> Router {
    Router::new()
        .route("/notes", get(get_notes))
        .with_state(supabase)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderMap;
    use tokio::net::TcpListener;

    use super::*;

    /// The key the fake project expects.
    const KEY: &str = "sb_secret_test";

    /// Serves a fake project's `/rest/v1/notes` on a free port, answering
    /// only requests that carry [`KEY`], and returns its URL.
    async fn fake_project() -> Result<String> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}", listener.local_addr()?);
        let api = Router::new().route(
            "/rest/v1/notes",
            get(|headers: HeaderMap| async move {
                if headers.get("apikey").is_some_and(|key| key == KEY) {
                    Ok(Json(vec![Note {
                        id: 1,
                        body: "first".to_string(),
                    }]))
                } else {
                    Err(StatusCode::UNAUTHORIZED)
                }
            }),
        );
        tokio::spawn(async move { axum::serve(listener, api).await });
        Ok(url)
    }

    #[tokio::test]
    async fn notes_are_read_with_the_secret_key() -> Result<()> {
        let url = fake_project().await?;
        let Json(notes) = get_notes(State(Supabase::with_key(&url, KEY)))
            .await
            .map_err(|status| Error::Supabase(status.to_string()))?;
        assert_eq!(
            notes,
            vec![Note {
                id: 1,
                body: "first".to_string()
            }]
        );
        Ok(())
    }

    #[tokio::test]
    async fn notes_are_unavailable_when_supabase_refuses() -> Result<()> {
        let url = fake_project().await?;
        let answer = get_notes(State(Supabase::with_key(&url, "sb_secret_wrong"))).await;
        assert_eq!(answer.err(), Some(StatusCode::SERVICE_UNAVAILABLE));
        Ok(())
    }

    /// The local stack's secret key, as `supabase status` prints it.
    fn local_secret_key() -> Result<String> {
        let out = std::process::Command::new("supabase")
            .args(["status", "--output", "env"])
            .output()?;
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("SECRET_KEY="))
            .map(|key| key.trim_matches('"').to_string())
            .ok_or_else(|| Error::Supabase("`supabase status` has no SECRET_KEY".to_string()))
    }

    #[tokio::test]
    #[ignore = "needs the local stack: `just test-live` runs it"]
    async fn the_notes_query_matches_the_schema() -> Result<()> {
        let url = SupabaseConfig::default().url;
        Supabase::with_key(&url, &local_secret_key()?)
            .notes()
            .await?;
        Ok(())
    }
}
