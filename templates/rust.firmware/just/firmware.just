# {if:just}
# The chip's target and the host's: the binary builds for the first, the
# library's tests run on the second.
fw_target := "riscv32imafc-esp-espidf"
host := `rustc -vV | sed -n 's/^host: //p'`
elf := "target" / fw_target / "release" / "{name}"

# ── Dev ───────────────────────────────────────────────────────

# Build the release firmware (the first build fetches and builds ESP-IDF)
[group('dev')]
build:
    cargo build --release

# Type-check the firmware
[group('dev')]
check:
    cargo check

# Run the library's tests on the host. Usage: just test [FILTER]
[group('dev')]
test *ARGS:
    cargo test --lib --target {{ host }} {{ ARGS }}

# Format Rust sources in place
[group('dev')]
fmt:
    cargo fmt

# Flash the release firmware and follow its log (board on USB; doesn't exit)
[group('dev')]
flash: build
    espflash flash --monitor {{ elf }}

# Follow the log of the flashed firmware (doesn't exit)
[group('dev')]
monitor:
    espflash monitor --elf {{ elf }}

# Write one image holding bootloader, partition table and app
[group('dev')]
image: build
    espflash save-image --chip esp32p4 --merge {{ elf }} target/{name}.bin

# ── Quality ───────────────────────────────────────────────────

# Check Rust formatting
[group('quality')]
fmt-check:
    cargo fmt --check

# Lint the firmware for the chip and the tests on the host
[group('quality')]
lint:
    cargo clippy --release -- -D warnings
    cargo clippy --lib --tests --target {{ host }} -- -D warnings
# {endif:just}
