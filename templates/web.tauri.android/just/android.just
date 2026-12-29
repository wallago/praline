# {if:just}
# ── Android ───────────────────────────────────────────────────

# Make the key that signs every APK of this repo, once (asks for a password)
[group('android')]
android-keystore:
    #!/usr/bin/env bash
    set -euo pipefail
    keystore="${ANDROID_KEYSTORE:-$HOME/.config/android-keys/{repo}.jks}"
    if [ -e "$keystore" ]; then
        echo "✗ $keystore already exists: an APK signed with another key can't update the installed app" >&2
        exit 1
    fi
    mkdir -p "$(dirname "$keystore")"
    keytool -genkeypair -keystore "$keystore" -storetype PKCS12 -alias {repo} \
        -keyalg RSA -keysize 4096 -validity 10000 -dname "CN={repo}"
    echo "✅ $keystore created. Back it up: losing it means uninstalling the app to update it."
    echo "Then hand it to CI, which signs the release APKs:"
    echo "  base64 -w0 '$keystore' | gh secret set ANDROID_KEYSTORE_BASE64"
    echo "  gh secret set ANDROID_KEYSTORE_PASSWORD"

# Run the app on the phone plugged in (or paired over Wi-Fi), reloading on change
[group('android')]
android-dev: android-init
    #!/usr/bin/env bash
    set -euo pipefail
    # The phone loads the page from this machine: Vite on 5173, its live
    # reload socket on 1421. A firewall must let both in from the LAN.
    echo "Phone not listed? \`adb devices\`; pair over Wi-Fi with \`adb pair\`."
    cargo tauri android dev

# Generate the Android project if it isn't there yet
[private]
android-init: install
    #!/usr/bin/env bash
    set -euo pipefail
    test -n "${ANDROID_HOME:-}" || { echo "✗ no Android SDK: run it in \`nix develop .#android\`" >&2; exit 1; }
    # The Android project is generated, not committed: `tauri.conf.json` and
    # `src-tauri/icons/` are its sources.
    test -d src-tauri/gen/android && exit 0
    cargo tauri android init --ci --skip-targets-install
    # `tauri icon` writes the launcher icons into the `gen/android` next to
    # its output folder: point a scratch `gen` at ours, and drop the rest.
    scratch="$(mktemp -d)"
    ln -s "$PWD/src-tauri/gen" "$scratch/gen"
    cargo tauri icon src-tauri/icons/icon.png --output "$scratch/icons"
    rm -rf "$scratch"

# Build the release APK for arm64 phones and sign it. Usage: just apk [OUT_DIR]
[group('android')]
apk OUT=".": android-init
    #!/usr/bin/env bash
    set -euo pipefail
    fail() { echo "✗ $1" >&2; exit 1; }
    test -n "${ANDROID_HOME:-}" || fail "no Android SDK: run it in \`nix develop .#android\`"
    keystore="${ANDROID_KEYSTORE:-$HOME/.config/android-keys/{repo}.jks}"
    test -f "$keystore" || fail "no key at $keystore: run \`just {just_mod}android-keystore\` first"
    if [ -z "${ANDROID_KEYSTORE_PASSWORD:-}" ]; then
        read -rsp "Password of $keystore: " ANDROID_KEYSTORE_PASSWORD
        echo
        export ANDROID_KEYSTORE_PASSWORD
    fi

    cargo tauri android build --apk --target aarch64 --ci

    mapfile -t unsigned < <(find src-tauri/gen/android/app/build/outputs/apk -name '*-release-unsigned.apk')
    test "${#unsigned[@]}" -eq 1 || fail "expected one unsigned APK, found: ${unsigned[*]}"
    version="$(node -p 'require("./package.json").version')"
    mkdir -p "{{ OUT }}"
    apk="{{ OUT }}/{name}-v$version.apk"
    aligned="$(mktemp --suffix .apk)"
    trap 'rm -f "$aligned"' EXIT
    # 16 KB pages for the native library, which Android 15+ phones want.
    zipalign -f -P 16 4 "${unsigned[0]}" "$aligned"
    apksigner sign --ks "$keystore" --ks-key-alias {repo} \
        --ks-pass env:ANDROID_KEYSTORE_PASSWORD --out "$apk" "$aligned"
    rm -f "$apk.idsig"
    apksigner verify "$apk"
    (cd "$(dirname "$apk")" && sha256sum "$(basename "$apk")" > "$(basename "$apk").sha256")
    echo "✅ $apk"
# {endif:just}
