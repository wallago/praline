use serde::Deserialize;

/// Where the local stack (`just db-start`) serves Postgres.
const LOCAL_DATABASE_URL: &str = "postgresql://postgres:postgres@127.0.0.1:54322/postgres";

/// Supabase Config.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct SupabaseConfig {
    /// Postgres connection string of the project's database.
    pub(crate) database_url: String,
}

impl Default for SupabaseConfig {
    fn default() -> Self {
        Self {
            database_url: LOCAL_DATABASE_URL.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_local_stack() {
        assert_eq!(SupabaseConfig::default().database_url, LOCAL_DATABASE_URL);
    }

    #[test]
    fn test_deserializes_toml() -> Result<(), toml::de::Error> {
        let config = toml::from_str::<SupabaseConfig>(
            r#"database_url = "postgresql://user:pass@db.example.com:5432/postgres""#,
        )?;
        assert_eq!(
            config.database_url,
            "postgresql://user:pass@db.example.com:5432/postgres"
        );
        assert!(toml::from_str::<SupabaseConfig>("database_url = 5432").is_err());
        Ok(())
    }
}
