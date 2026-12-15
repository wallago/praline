# {if:just}
# ── Simulation ────────────────────────────────────────────────

# Boot the firmware in Wokwi until its heartbeat logs (needs wokwi-cli and $WOKWI_CLI_TOKEN)
[group('sim')]
sim:
    # {if:rust.firmware.wifi}
    WIFI_SSID=Wokwi-GUEST just image
    # {endif:rust.firmware.wifi}
    # {ifnot:rust.firmware.wifi}
    just image
    # {endif:rust.firmware.wifi}
    wokwi-cli --timeout 60000 --expect-text "up 0m" .
# {endif:just}
