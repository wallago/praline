# ── Templates ─────────────────────────────────────────────────

# Generate each setup, then run its own `just ci` (slow, needs crates.io, npm and the dev shell's tools)
[group('templates')]
e2e *ARGS:
    cargo nextest run --test e2e --run-ignored only -E 'not test(/_apk$/) and not test(/supabase/) and not test(/_firmware_/)' {{ ARGS }}

# Build and sign a generated Android app's APK (downloads the Android SDK and Gradle)
[group('templates')]
e2e-android:
    cargo nextest run --test e2e --run-ignored only -E 'test(/_apk$/)'

# Generate each Supabase setup and run its gate against a local stack (needs Docker)
[group('templates')]
e2e-supabase:
    cargo nextest run --test e2e --run-ignored only -E 'test(/supabase/)'

# Build, lint and test generated ESP32-P4 firmwares (downloads and builds ESP-IDF)
[group('templates')]
e2e-firmware:
    cargo nextest run --test e2e --run-ignored only -E 'test(/_firmware_/)'

# Re-lock the web.react template after editing its package.json: lock it with
# and without web.supabase, and keep supabase-js's lines in `{if:}` blocks
[group('templates')]
web-lock:
    #!/usr/bin/env bash
    set -euo pipefail
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    for variant in plain supabase; do
        opts=(--opt web --opt web.react)
        [ "$variant" = supabase ] && opts+=(--opt supabase --opt web.supabase)
        cargo run --quiet -- --headless --name lock --owner lock --desc lock \
            --dest "$tmp/$variant" "${opts[@]}"
        (cd "$tmp/$variant/lock" && pnpm install --lockfile-only)
    done
    # Lines only the supabase variant has go in `{if:web.supabase}` blocks;
    # a line it changes or drops can't be expressed that way, so it fails.
    diff \
        --unchanged-group-format='%=' \
        --new-group-format=$'# {if:web.supabase}\n%># {endif:web.supabase}\n' \
        --old-group-format='' --changed-group-format='' \
        "$tmp/plain/lock/pnpm-lock.yaml" "$tmp/supabase/lock/pnpm-lock.yaml" \
        > "$tmp/merged.yaml" || [ $? -eq 1 ]
    diff -q <(grep -v '{.*if:web.supabase}' "$tmp/merged.yaml") "$tmp/supabase/lock/pnpm-lock.yaml" >/dev/null \
        || { echo "web.supabase changes shared lockfile lines: can't keep one template" >&2; exit 1; }
    cp "$tmp/merged.yaml" templates/web.react/pnpm-lock.yaml
