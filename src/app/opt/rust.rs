use include_dir::{Dir, include_dir};

use crate::app::{
    category::Category,
    opt::{Emit, OptDef, OptId, Scope},
};

/// `rust.firmware` templates.
static RUST_FIRMWARE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.firmware");
/// `rust.firmware.wifi` templates.
static RUST_FIRMWARE_WIFI: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/templates/rust.firmware.wifi");
/// `rust.firmware.wokwi` templates.
static RUST_FIRMWARE_WOKWI: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/templates/rust.firmware.wokwi");
/// `rust` templates.
static RUST: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust");
/// `rust.common` templates.
static RUST_COMMON: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.common");
/// `rust.server` templates.
static RUST_SERVER: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.server");
/// `rust.server.ws` templates.
static RUST_SERVER_WS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.server.ws");
/// `rust.server.supabase` templates.
static RUST_SERVER_SUPABASE: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/templates/rust.server.supabase");
/// `rust.can` templates.
static RUST_CAN: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.can");
/// `rust.client_ws` templates.
static RUST_CLIENT_WS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.client_ws");
/// `rust.notify` templates.
static RUST_NOTIF: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.notif");
/// `rust.mcp` templates.
static RUST_MCP: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.mcp");
/// `rust.mcp.http` templates.
static RUST_MCP_HTTP: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/rust.mcp.http");
/// `cargo.deny` templates.
static CARGO_DENY: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/cargo.deny");
/// `cargo.audit` templates.
static CARGO_AUDIT: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/cargo.audit");
/// `cargo.udeps` templates.
static CARGO_UDEPS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/cargo.udeps");
/// `cargo.codecov` templates.
static CARGO_CODECOV: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates/cargo.codecov");

impl OptId {
    /// Rust option definition.
    pub(super) fn def_rust() -> OptDef {
        OptDef {
            desc: "Rust app, built with the nightly toolchain from the flake.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST),
            ..OptDef::default()
        }
    }

    /// Rust common option definition.
    pub(super) fn def_rust_common() -> OptDef {
        OptDef {
            parent: Some(Self::Rust),
            desc: "Binary crate: args, TOML config, errors, tracing, tests.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_COMMON),
            ..OptDef::default()
        }
    }

    /// Rust Firmware option definition.
    pub(super) fn def_rust_firmware() -> OptDef {
        OptDef {
            parent: Some(Self::Rust),
            conflicts: &[Self::RustCommon],
            desc: "ESP32-P4 firmware on ESP-IDF's std, flashed with espflash.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_FIRMWARE),
            ..OptDef::default()
        }
    }

    /// Rust Firmware Wi-Fi option definition.
    pub(super) fn def_rust_firmware_wifi() -> OptDef {
        OptDef {
            parent: Some(Self::RustFirmware),
            desc: "Wi-Fi station through a co-processor (esp_hosted), network set at build.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_FIRMWARE_WIFI),
            ..OptDef::default()
        }
    }

    /// Rust Firmware Wokwi option definition.
    pub(super) fn def_rust_firmware_wokwi() -> OptDef {
        OptDef {
            parent: Some(Self::RustFirmware),
            desc: "Boot the firmware in Wokwi's simulator, locally and in CI.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_FIRMWARE_WOKWI),
            // Its CI job builds and boots the image at the repo's root.
            single_app_only: true,
            ..OptDef::default()
        }
    }

    /// Rust Server option definition.
    pub(super) fn def_rust_server() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            conflicts: &[Self::RustClientWS],
            desc: "HTTP server with axum, run next to the other components.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_SERVER),
            ..OptDef::default()
        }
    }

    /// Rust Server Supabase option definition.
    pub(super) fn def_rust_server_supabase() -> OptDef {
        OptDef {
            parent: Some(Self::RustServer),
            requires: &[Self::Supabase],
            desc: "Read Supabase with the secret key, through its REST API: a GET /notes route.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_SERVER_SUPABASE),
            ..OptDef::default()
        }
    }

    /// Rust Server Websocket layer option definition.
    pub(super) fn def_rust_server_ws() -> OptDef {
        OptDef {
            parent: Some(Self::RustServer),
            desc: "WebSocket endpoint on the server.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_SERVER_WS),
            ..OptDef::default()
        }
    }

    /// Rust CAN layer option definition.
    pub(super) fn def_rust_can() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "CAN bus reader and writer over SocketCAN.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_CAN),
            ..OptDef::default()
        }
    }

    /// Rust client Websocket option definition.
    pub(super) fn def_rust_client_ws() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "WebSocket client that connects to a server.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_CLIENT_WS),
            ..OptDef::default()
        }
    }

    /// Rust notify option definition.
    pub(super) fn def_rust_notif() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "Desktop notifications for the messages other components send.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_NOTIF),
            ..OptDef::default()
        }
    }

    /// Rust MCP server option definition.
    pub(super) fn def_rust_mcp() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            // Both own stdin: the MCP client speaks over it.
            conflicts: &[Self::RustClientWS],
            desc: "MCP server over stdio, built on rmcp.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_MCP),
            ..OptDef::default()
        }
    }

    /// Rust MCP over Streamable HTTP option definition.
    pub(super) fn def_rust_mcp_http() -> OptDef {
        OptDef {
            parent: Some(Self::RustMcp),
            requires: &[Self::RustServer],
            desc: "Serve MCP over HTTP at /mcp, for remote clients.",
            _category: Some(Category::Build),
            emit: Emit::Dir(&RUST_MCP_HTTP),
            ..OptDef::default()
        }
    }

    /// Rust cargo-deny option definition.
    pub(super) fn def_cargo_deny() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "Check licences, banned crates, sources and advisories with cargo-deny.",
            _category: Some(Category::Security),
            default: true,
            emit: Emit::Dir(&CARGO_DENY),
            scope: Scope::Repo,
            ..OptDef::default()
        }
    }

    /// Rust cargo-audit option definition.
    pub(super) fn def_cargo_audit() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "Audit dependencies against the RustSec advisory DB with cargo-audit.",
            _category: Some(Category::Security),
            default: true,
            emit: Emit::Dir(&CARGO_AUDIT),
            scope: Scope::Repo,
            ..OptDef::default()
        }
    }

    /// Rust cargo-machete option definition.
    pub(super) fn def_cargo_udeps() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            desc: "Fail on unused dependencies with cargo-machete.",
            _category: Some(Category::Lint),
            default: true,
            emit: Emit::Dir(&CARGO_UDEPS),
            scope: Scope::Repo,
            ..OptDef::default()
        }
    }

    /// Rust Codecov option definition.
    pub(super) fn def_cargo_codecov() -> OptDef {
        OptDef {
            parent: Some(Self::RustCommon),
            // The upload is a CI job; it needs the repo's CODECOV_TOKEN secret.
            requires: &[Self::GithubCi],
            desc: "Coverage with cargo-llvm-cov, uploaded to Codecov from CI.",
            _category: Some(Category::Test),
            emit: Emit::Dir(&CARGO_CODECOV),
            scope: Scope::Repo,
            ..OptDef::default()
        }
    }
}
