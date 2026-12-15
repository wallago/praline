//! Joins the network set at build time, through the Wi-Fi co-processor.

use std::thread;

use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    hal::modem::WifiModemPeripheral,
    nvs::EspDefaultNvsPartition,
    sys::EspError,
    wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi},
};
use {ident}::{backoff, credentials::Credentials};

/// Starts Wi-Fi and joins the build's network, retrying with
/// [`backoff::delay`]. Without a network it starts nothing.
pub(crate) fn start(
    modem: impl WifiModemPeripheral + 'static,
) -> Result<Option<BlockingWifi<EspWifi<'static>>>, EspError> {
    let Some(creds) = Credentials::from_build() else {
        log::warn!("no WIFI_SSID at build time, Wi-Fi stays off");
        return Ok(None);
    };
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;
    let mut wifi = BlockingWifi::wrap(EspWifi::new(modem, sysloop.clone(), Some(nvs))?, sysloop)?;
    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: creds.ssid.as_str().try_into().unwrap_or_default(),
        password: creds.password.as_str().try_into().unwrap_or_default(),
        auth_method: if creds.is_open() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        },
        ..Default::default()
    }))?;
    wifi.start()?;
    let mut failures = 0;
    while let Err(err) = wifi.connect().and_then(|()| wifi.wait_netif_up()) {
        let wait = backoff::delay(failures);
        log::warn!(
            "joining {} failed ({err}), retrying in {wait:?}",
            creds.ssid
        );
        thread::sleep(wait);
        failures = failures.saturating_add(1);
    }
    let ip = wifi.wifi().sta_netif().get_ip_info()?.ip;
    log::info!("Wi-Fi up on {} as {ip}", creds.ssid);
    Ok(Some(wifi))
}
