use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;
use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};

use crate::{config::supabase::SupabaseConfig, prelude::*};

/// A row of `public.notes`, as `GET /notes` answers it.
#[derive(Debug, FromRow, PartialEq, Eq, Serialize)]
pub(crate) struct Note {
    /// Row id.
    pub(crate) id: i64,
    /// What the note says.
    pub(crate) body: String,
}

/// Pool on the database. It connects on first use, so the server starts, and
/// `/health` answers, while the database is down.
///
/// # Errors
///
/// Returns an error if `database_url` isn't a valid Postgres URL.
pub(super) fn pool(config: &SupabaseConfig) -> Result<PgPool> {
    Ok(PgPoolOptions::new().connect_lazy(&config.database_url)?)
}

/// Every note, oldest first.
async fn list(pool: &PgPool) -> sqlx::Result<Vec<Note>> {
    sqlx::query_as("select id, body from public.notes order by created_at")
        .fetch_all(pool)
        .await
}

/// `GET /notes`: 503 while the database can't answer.
async fn get_notes(State(pool): State<PgPool>) -> std::result::Result<Json<Vec<Note>>, StatusCode> {
    list(&pool).await.map(Json).map_err(|error| {
        tracing::error!("Listing notes failed: {error}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// Routes reading the database.
pub(super) fn routes(pool: PgPool) -> Router {
    Router::new()
        .route("/notes", get(get_notes))
        .with_state(pool)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn notes_are_unavailable_without_a_database() -> Result<()> {
        // Nothing listens on port 1, so the query fails fast.
        let pool = PgPoolOptions::new()
            .acquire_timeout(Duration::from_secs(1))
            .connect_lazy("postgresql://postgres@127.0.0.1:1/postgres")?;
        let answer = get_notes(State(pool)).await;
        assert_eq!(answer.err(), Some(StatusCode::SERVICE_UNAVAILABLE));
        Ok(())
    }

    #[test]
    fn a_bad_url_is_an_error() {
        let config = SupabaseConfig {
            database_url: "not a url".to_string(),
        };
        assert!(matches!(pool(&config), Err(Error::Database(_))));
    }

    #[tokio::test]
    #[ignore = "needs the local stack: `just test-live` runs it"]
    async fn the_notes_query_matches_the_schema() -> Result<()> {
        list(&pool(&SupabaseConfig::default())?).await?;
        Ok(())
    }
}
