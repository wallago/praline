//! Firmware entry point: sets up ESP-IDF, then logs a heartbeat.

use std::{
    thread,
    time::{Duration, Instant},
};

// {slot:firmware.uses}
use esp_idf_svc::sys::EspError;

// {slot:firmware.mods}

/// How often the heartbeat logs.
const HEARTBEAT: Duration = Duration::from_secs(10);

/// Brings the chip up, then logs a heartbeat until reset.
fn main() -> Result<(), EspError> {
    // Keeps ESP-IDF's patches to the runtime linked in.
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    log::info!("{name} {}", env!("CARGO_PKG_VERSION"));
    let started = Instant::now();
    // {slot:firmware.main}

    loop {
        log::info!("up {}", {ident}::uptime::format(started.elapsed()));
        thread::sleep(HEARTBEAT);
    }
}
