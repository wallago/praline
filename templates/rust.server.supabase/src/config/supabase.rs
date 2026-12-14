use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::prelude::*;

/// Where the local stack (`just db-start`) serves the API.
const LOCAL_URL: &str = "http://127.0.0.1:54321";

/// Environment variable read for the secret key when no `key_file` is set.
const KEY_ENV: &str = "SUPABASE_SECRET_KEY";

/// Supabase Config.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct SupabaseConfig {
    /// Project URL, like `https://<project ref>.supabase.co`.
    pub(crate) url: String,
    /// File holding the project's secret key; without it, the key comes from
    /// `$SUPABASE_SECRET_KEY`. Never put the key itself in the config.
    pub(crate) key_file: Option<PathBuf>,
}

impl Default for SupabaseConfig {
    fn default() -> Self {
        Self {
            url: LOCAL_URL.to_string(),
            key_file: None,
        }
    }
}

impl SupabaseConfig {
    /// The secret key: the content of `key_file`, else `$SUPABASE_SECRET_KEY`.
    /// The local stack's is in `supabase status`.
    ///
    /// # Errors
    ///
    /// Returns an error if `key_file` can't be read, or if neither gives a key.
    pub(crate) fn secret_key(&self) -> Result<String> {
        let key = match &self.key_file {
            Some(path) => read_key(path)?,
            None => std::env::var(KEY_ENV).unwrap_or_default(),
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(Error::Config(format!(
                "no Supabase secret key: set `[supabase] key_file` or ${KEY_ENV} \
                 (`supabase status` shows the local stack's)"
            )));
        }
        Ok(key.to_string())
    }
}

/// Reads a key file, naming it on failure.
fn read_key(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .map_err(|error| Error::Config(format!("{}: {error}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_local_stack() {
        let config = SupabaseConfig::default();
        assert_eq!(config.url, LOCAL_URL);
        assert_eq!(config.key_file, None);
    }

    #[test]
    fn test_deserializes_toml() -> std::result::Result<(), toml::de::Error> {
        let config = toml::from_str::<SupabaseConfig>(
            "url = \"https://abc.supabase.co\"\nkey_file = \"/run/secrets/key\"",
        )?;
        assert_eq!(config.url, "https://abc.supabase.co");
        assert_eq!(config.key_file, Some(PathBuf::from("/run/secrets/key")));
        assert!(toml::from_str::<SupabaseConfig>("key = \"sb_secret_x\"").is_err());
        Ok(())
    }

    #[test]
    fn the_key_file_is_read_and_trimmed() -> Result<()> {
        let path = std::env::temp_dir().join(format!("supabase-key-{}", std::process::id()));
        std::fs::write(&path, "sb_secret_abc\n")?;
        let config = SupabaseConfig {
            key_file: Some(path),
            ..SupabaseConfig::default()
        };
        assert_eq!(config.secret_key()?, "sb_secret_abc");
        Ok(())
    }

    #[test]
    fn an_empty_key_file_is_an_error() {
        let config = SupabaseConfig {
            url: "https://abc.supabase.co".to_string(),
            key_file: Some(PathBuf::from("/dev/null")),
        };
        assert!(matches!(config.secret_key(), Err(Error::Config(msg)) if msg.contains("key_file")));
    }

    #[test]
    fn a_missing_key_file_is_an_error() {
        let config = SupabaseConfig {
            key_file: Some(PathBuf::from("/nonexistent/key")),
            ..SupabaseConfig::default()
        };
        assert!(
            matches!(config.secret_key(), Err(Error::Config(msg)) if msg.contains("/nonexistent/key"))
        );
    }
}
