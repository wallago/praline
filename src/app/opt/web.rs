use include_dir::{Dir, include_dir};

use crate::app::{
    category::Category,
    opt::{Emit, OptDef, OptId},
};

/// `web.react` templates.
static WEB_REACT: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.react");
/// `web.pages` templates.
static WEB_PAGES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.pages");
/// `web.pwa` templates.
static WEB_PWA: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.pwa");
/// `web.supabase` templates.
static WEB_SUPABASE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.supabase");
/// `web.tauri` templates.
static WEB_TAURI: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.tauri");
/// `web.tauri.android` templates.
static WEB_TAURI_ANDROID: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.tauri.android");
/// `web.tauri.notif` templates.
static WEB_TAURI_NOTIF: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/web.tauri.notif");

impl OptId {
    /// Web option definition: a group, switching the `{if:web}` blocks the
    /// repo-wide files share between every web stack.
    pub(super) fn def_web() -> OptDef {
        OptDef {
            // Both own `src/` and the flake package.
            conflicts: &[Self::Rust, Self::FlakePackage],
            desc: "Website or web app, built with Node and pnpm.",
            _category: Some(Category::Build),
            emit: Emit::Flag,
            ..OptDef::default()
        }
    }

    /// Web React option definition.
    pub(super) fn def_web_react() -> OptDef {
        OptDef {
            parent: Some(Self::Web),
            desc: "Vite + React + TypeScript app, tested with Vitest, linted by Biome.",
            _category: Some(Category::Build),
            default: true,
            emit: Emit::Dir(&WEB_REACT),
            ..OptDef::default()
        }
    }

    /// Web Pages option definition.
    pub(super) fn def_web_pages() -> OptDef {
        OptDef {
            parent: Some(Self::WebReact),
            requires: &[Self::GithubCi],
            desc: "Deploy the built site to GitHub Pages on every push to main.",
            _category: Some(Category::Release),
            emit: Emit::Dir(&WEB_PAGES),
            single_app_only: true,
            ..OptDef::default()
        }
    }

    /// Web PWA option definition.
    pub(super) fn def_web_pwa() -> OptDef {
        OptDef {
            parent: Some(Self::WebReact),
            desc: "Installable PWA: web manifest, icons and an offline service worker.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&WEB_PWA),
            ..OptDef::default()
        }
    }

    /// Web Supabase option definition.
    pub(super) fn def_web_supabase() -> OptDef {
        OptDef {
            parent: Some(Self::WebReact),
            requires: &[Self::Supabase],
            desc: "Typed Supabase client, its types generated from the migrations.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&WEB_SUPABASE),
            ..OptDef::default()
        }
    }

    /// Web Tauri option definition.
    pub(super) fn def_web_tauri() -> OptDef {
        OptDef {
            parent: Some(Self::WebReact),
            desc: "Tauri 2 app: the built site in a native window, checked with the rest.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&WEB_TAURI),
            ..OptDef::default()
        }
    }

    /// Web Tauri Android option definition.
    pub(super) fn def_web_tauri_android() -> OptDef {
        OptDef {
            parent: Some(Self::WebTauri),
            desc: "Signed Android APK, attached to each GitHub release for Obtainium.",
            _category: Some(Category::Release),
            emit: Emit::Dir(&WEB_TAURI_ANDROID),
            ..OptDef::default()
        }
    }

    /// Web Tauri notification option definition.
    pub(super) fn def_web_tauri_notif() -> OptDef {
        OptDef {
            parent: Some(Self::WebTauri),
            desc: "Native notifications, desktop and Android, through the Web Notification API.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&WEB_TAURI_NOTIF),
            ..OptDef::default()
        }
    }
}
