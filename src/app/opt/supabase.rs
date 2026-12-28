use include_dir::{Dir, include_dir};

use crate::app::{
    category::Category,
    opt::{Emit, OptDef, OptId, Scope},
};

/// `supabase` templates.
static SUPABASE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/supabase");

impl OptId {
    /// Supabase option definition: the database every app of the repo shares.
    pub(super) fn def_supabase() -> OptDef {
        OptDef {
            desc: "Supabase database: migrations, seed, pgTAP tests and a local stack in Docker.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&SUPABASE),
            scope: Scope::Repo,
            ..OptDef::default()
        }
    }
}
