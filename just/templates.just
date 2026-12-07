# ── Templates ─────────────────────────────────────────────────

# Generate each setup, then run its own `just ci` (slow, needs crates.io, npm and the dev shell's tools)
[group('templates')]
e2e *ARGS:
    cargo nextest run --test e2e --run-ignored only -E 'not test(/_apk$/)' {{ ARGS }}

# Build and sign a generated Android app's APK (downloads the Android SDK and Gradle)
[group('templates')]
e2e-android:
    cargo nextest run --test e2e --run-ignored only -E 'test(/_apk$/)'

# Re-lock the web.react template after editing its package.json
[group('templates')]
web-lock:
    cd templates/web.react && pnpm install --lockfile-only
