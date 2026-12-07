# {if:just}
# ── Dev ───────────────────────────────────────────────────────

# Install the locked dependencies
[group('dev')]
install:
    pnpm install --frozen-lockfile

# Serve the app with hot reload
[group('dev')]
dev: install
    pnpm exec vite
# {if:web.tauri}

# Open the app in a desktop window, reloading on change
[group('dev')]
tauri-dev: install
    cargo tauri dev
# {endif:web.tauri}

# Build the site into `dist/`. Usage: just build [VITE_ARGS]
[group('dev')]
build *ARGS: install
    pnpm exec vite build {{ ARGS }}

# Type-check every source file (fast feedback, no build)
[group('dev')]
check: install
    pnpm exec tsc --noEmit
    # {if:web.pwa}
    pnpm exec tsc --noEmit -p tsconfig.sw.json
    # {endif:web.pwa}
    # {if:web.tauri}
    cargo check --manifest-path src-tauri/Cargo.toml --all-targets
    # {endif:web.tauri}

# Run the test suite. Usage: just test [FILTER]
[group('dev')]
test *ARGS: install
    pnpm exec vitest run {{ ARGS }}
    # {if:web.tauri}
    cargo test --manifest-path src-tauri/Cargo.toml
    # {endif:web.tauri}

# Format sources and sort imports in place
[group('dev')]
fmt: install
    pnpm exec biome check --write --linter-enabled=false
    # {if:web.tauri}
    cargo fmt --manifest-path src-tauri/Cargo.toml
    # {endif:web.tauri}

# ── Quality ───────────────────────────────────────────────────

# Check formatting and import order
[group('quality')]
fmt-check: install
    pnpm exec biome check --linter-enabled=false
    # {if:web.tauri}
    cargo fmt --manifest-path src-tauri/Cargo.toml --check
    # {endif:web.tauri}

# Lint, treating warnings as errors
[group('quality')]
lint: install
    pnpm exec biome lint --error-on-warnings
    # {if:web.tauri}
    cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
    # {endif:web.tauri}
# {endif:just}
