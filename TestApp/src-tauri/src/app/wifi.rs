use std::sync::Mutex;
use windows::{
    core::HSTRING,
    Devices::{WiFi::*, WiFiDirect::*},
    Security::Credentials::PasswordCredential,
};

static RADIO: Mutex<Option<WiFiDirectAdvertisementPublisher>> = Mutex::new(None);

pub fn stop() {
    if let Some(radio) = RADIO.lock().unwrap().take() {
        let _ = radio.Stop();
    }
}

// Legacy mode lets an ordinary Wi-Fi station join without an upstream connection.
fn configure(ssid: &str, key: &str, host: bool) -> windows::core::Result<bool> {
    let password = PasswordCredential::new()?;
    password.SetPassword(&HSTRING::from(key))?;
    let name = HSTRING::from(ssid);
    if host {
        stop();
        let radio = WiFiDirectAdvertisementPublisher::new()?;
        let ad = radio.Advertisement()?;
        ad.SetIsAutonomousGroupOwnerEnabled(true)?;
        let legacy = ad.LegacySettings()?;
        legacy.SetIsEnabled(true)?;
        legacy.SetSsid(&name)?;
        legacy.SetPassphrase(&password)?;
        radio.Start()?;
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(150));
            match radio.Status()? {
                WiFiDirectAdvertisementPublisherStatus::Started => {
                    *RADIO.lock().unwrap() = Some(radio);
                    return Ok(true);
                }
                WiFiDirectAdvertisementPublisherStatus::Aborted => break,
                _ => {}
            }
        }
        let _ = radio.Stop();
    } else {
        if WiFiAdapter::RequestAccessAsync()?.get()? != WiFiAccessStatus::Allowed {
            return Ok(false);
        }
        for adapter in WiFiAdapter::FindAllAdaptersAsync()?.get()? {
            adapter.ScanAsync()?.get()?;
            for network in adapter.NetworkReport()?.AvailableNetworks()? {
                if network.Ssid()? == name {
                    let result = adapter
                        .ConnectWithPasswordCredentialAsync(
                            &network,
                            WiFiReconnectionKind::Manual,
                            &password,
                        )?
                        .get()?;
                    return Ok(result.ConnectionStatus()? == WiFiConnectionStatus::Success);
                }
            }
        }
    }
    Ok(false)
}

pub async fn setup_wifi(ssid: String, key: String, host: bool) -> Result<(), String> {
    if !ssid.starts_with("ACRUX-")
        || ssid.len() != 10
        || key.len() != 10
        || !key.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err("Revisá el nombre de red y la clave.".into());
    }
    let ok = tauri::async_runtime::spawn_blocking(move || configure(&ssid, &key, host))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Windows · {e}"))?;
    if ok {
        Ok(())
    } else {
        Err("Revisá el adaptador, la clave y los permisos de Wi-Fi de Windows.".into())
    }
}

pub fn addresses() -> Vec<String> {
    windows::Networking::Connectivity::NetworkInformation::GetHostNames()
        .map(|names| {
            names
                .into_iter()
                .filter_map(|n| {
                    n.RawName()
                        .ok()?
                        .to_string()
                        .parse::<std::net::Ipv4Addr>()
                        .ok()
                })
                .filter(|ip| !ip.is_loopback() && !ip.is_link_local())
                .map(|ip| ip.to_string())
                .collect()
        })
        .unwrap_or_default()
}
