use std::collections::HashMap;

use anyhow::{Context as _, anyhow, bail};
use zbus::{
    Connection, Proxy,
    zvariant::{Array, OwnedObjectPath, OwnedValue, Value},
};

const SERVICE: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIFI_DEVICE: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const ACCESS_POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const ACTIVE_CONNECTION: &str = "org.freedesktop.NetworkManager.Connection.Active";

#[derive(Debug, Clone, Default)]
pub struct NetworkOverview {
    pub network_manager_available: bool,
    pub ethernet_interface: Option<String>,
    pub ethernet_carrier: bool,
    pub ethernet_connected: bool,
    pub wifi_available: bool,
    pub wifi_interface: Option<String>,
    pub connected_ssid: Option<String>,
    pub ip_addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub ssid_bytes: Vec<u8>,
    pub strength: u8,
    pub secured: bool,
    pub in_use: bool,
}

pub async fn overview() -> anyhow::Result<NetworkOverview> {
    let connection = match system_bus().await {
        Ok(connection) => connection,
        Err(_) => return Ok(sysfs_overview()),
    };
    let manager = match manager_proxy(&connection).await {
        Ok(manager) => manager,
        Err(_) => return Ok(sysfs_overview()),
    };
    let devices: Vec<OwnedObjectPath> = match manager.call("GetDevices", &()).await {
        Ok(devices) => devices,
        Err(_) => return Ok(sysfs_overview()),
    };

    let mut overview = NetworkOverview {
        network_manager_available: true,
        ..NetworkOverview::default()
    };
    for path in devices {
        let device = Proxy::new(&connection, SERVICE, path.as_str(), DEVICE).await?;
        let device_type: u32 = device.get_property("DeviceType").await?;
        let interface: String = device.get_property("Interface").await?;
        let state: u32 = device.get_property("State").await.unwrap_or_default();

        match device_type {
            1 => {
                let carrier = read_carrier(&interface);
                if state == 100 && carrier {
                    overview.ethernet_connected = true;
                    overview.ethernet_carrier = true;
                    overview.ethernet_interface = Some(interface.clone());
                    overview.ip_addresses = read_ip_addresses(&connection, &device).await;
                }
                if overview.ethernet_interface.is_none() {
                    overview.ethernet_carrier = carrier;
                    overview.ethernet_interface = Some(interface.clone());
                } else if !overview.ethernet_carrier && read_carrier(&interface) {
                    overview.ethernet_carrier = true;
                    overview.ethernet_interface = Some(interface.clone());
                }
            }
            2 => {
                overview.wifi_available = true;
                if overview.wifi_interface.is_none() {
                    overview.wifi_interface = Some(interface);
                    if state == 100 {
                        let wireless =
                            Proxy::new(&connection, SERVICE, path.as_str(), WIFI_DEVICE).await?;
                        let active: OwnedObjectPath =
                            wireless.get_property("ActiveAccessPoint").await?;
                        if active.as_str() != "/" {
                            overview.connected_ssid =
                                access_point_ssid(&connection, active.as_str()).await.ok();
                            overview.ip_addresses = read_ip_addresses(&connection, &device).await;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(overview)
}

/// Ask NetworkManager to scan. The caller waits asynchronously before reading
/// the access point list so the UI thread is never blocked.
pub async fn request_wifi_scan() -> anyhow::Result<()> {
    let connection = system_bus().await?;
    let (device_path, _) = wifi_device(&connection).await?;
    let wireless = Proxy::new(&connection, SERVICE, device_path.as_str(), WIFI_DEVICE).await?;
    let options = HashMap::<String, OwnedValue>::new();
    wireless
        .call_method("RequestScan", &(options,))
        .await
        .context("NetworkManager rejected the wireless scan")?;
    Ok(())
}

pub async fn wifi_networks() -> anyhow::Result<Vec<WifiNetwork>> {
    let connection = system_bus().await?;
    let (device_path, _) = wifi_device(&connection).await?;
    let wireless = Proxy::new(&connection, SERVICE, device_path.as_str(), WIFI_DEVICE).await?;
    let paths: Vec<OwnedObjectPath> = wireless.get_property("AccessPoints").await?;
    let active: OwnedObjectPath = wireless.get_property("ActiveAccessPoint").await?;
    let active_path = active.as_str();
    let mut by_ssid = HashMap::<Vec<u8>, WifiNetwork>::with_capacity(paths.len());

    for path in paths {
        let access_point = Proxy::new(&connection, SERVICE, path.as_str(), ACCESS_POINT).await?;
        let ssid_bytes = access_point_ssid_bytes(&access_point).await?;
        let ssid = String::from_utf8_lossy(&ssid_bytes).into_owned();
        if ssid.is_empty() {
            continue;
        }
        let strength: u8 = access_point
            .get_property("Strength")
            .await
            .unwrap_or_default();
        let flags: u32 = access_point.get_property("Flags").await.unwrap_or_default();
        let wpa_flags: u32 = access_point
            .get_property("WpaFlags")
            .await
            .unwrap_or_default();
        let rsn_flags: u32 = access_point
            .get_property("RsnFlags")
            .await
            .unwrap_or_default();
        let found = WifiNetwork {
            ssid,
            ssid_bytes: ssid_bytes.clone(),
            strength,
            secured: flags != 0 || wpa_flags != 0 || rsn_flags != 0,
            in_use: path.as_str() == active_path,
        };
        by_ssid
            .entry(ssid_bytes)
            .and_modify(|current| {
                let in_use = current.in_use || found.in_use;
                if found.strength > current.strength {
                    *current = found.clone();
                }
                current.in_use = in_use;
            })
            .or_insert(found);
    }

    let mut found = by_ssid.into_values().collect::<Vec<_>>();
    found.sort_by(|a, b| b.strength.cmp(&a.strength).then(a.ssid.cmp(&b.ssid)));
    Ok(found)
}

/// Create and activate a NetworkManager profile. The secret is sent only over
/// the system bus to NetworkManager and is never logged or written by Prisma.
pub async fn connect_wifi(
    ssid_bytes: &[u8],
    display_name: &str,
    password: Option<&str>,
) -> anyhow::Result<String> {
    let connection = system_bus().await?;
    let (device_path, _) = wifi_device(&connection).await?;
    let manager = manager_proxy(&connection).await?;
    let settings = connection_settings(ssid_bytes, display_name, password)?;
    let specific_object = OwnedObjectPath::try_from("/")?;
    let (profile, active): (OwnedObjectPath, OwnedObjectPath) = manager
        .call(
            "AddAndActivateConnection",
            &(settings, device_path, specific_object),
        )
        .await
        .context("NetworkManager could not start the wireless connection")?;
    let _ = profile;
    Ok(active.to_string())
}

/// NetworkManager ActiveConnection.State: 1 is activating, 2 activated, and
/// 4 deactivated. Errors from the daemon are returned without secret values.
pub async fn active_connection_status(path: &str) -> anyhow::Result<(u32, u32)> {
    let connection = system_bus().await?;
    let active = Proxy::new(&connection, SERVICE, path, ACTIVE_CONNECTION).await?;
    let state: u32 = active.get_property("State").await?;
    if state != 4 {
        return Ok((state, 0));
    }
    let devices: Vec<OwnedObjectPath> = active.get_property("Devices").await?;
    let Some(device_path) = devices.first() else {
        return Ok((state, 0));
    };
    let device = Proxy::new(&connection, SERVICE, device_path.as_str(), DEVICE).await?;
    let (_, reason): (u32, u32) = device.get_property("StateReason").await?;
    Ok((state, reason))
}

pub async fn deactivate_connection(path: &str) -> anyhow::Result<()> {
    let connection = system_bus().await?;
    let manager = manager_proxy(&connection).await?;
    let active_path = OwnedObjectPath::try_from(path.to_string())?;
    manager
        .call_method("DeactivateConnection", &(active_path,))
        .await
        .context("NetworkManager could not cancel the connection attempt")?;
    Ok(())
}

async fn system_bus() -> anyhow::Result<Connection> {
    Connection::system()
        .await
        .context("NetworkManager is unavailable: could not connect to the system D-Bus")
}

async fn manager_proxy(connection: &Connection) -> anyhow::Result<Proxy<'_>> {
    Proxy::new(connection, SERVICE, ROOT, SERVICE)
        .await
        .context("NetworkManager is unavailable")
}

async fn wifi_device(connection: &Connection) -> anyhow::Result<(OwnedObjectPath, String)> {
    let manager = manager_proxy(connection).await?;
    let devices: Vec<OwnedObjectPath> = manager.call("GetDevices", &()).await?;
    for path in devices {
        let device = Proxy::new(connection, SERVICE, path.as_str(), DEVICE).await?;
        let device_type: u32 = device.get_property("DeviceType").await.unwrap_or_default();
        if device_type == 2 {
            let interface: String = device.get_property("Interface").await?;
            return Ok((path, interface));
        }
    }
    bail!("No wireless adapter is available")
}

async fn access_point_ssid(connection: &Connection, path: &str) -> anyhow::Result<String> {
    let access_point = Proxy::new(connection, SERVICE, path, ACCESS_POINT).await?;
    access_point_ssid_from_proxy(&access_point).await
}

async fn access_point_ssid_from_proxy(proxy: &Proxy<'_>) -> anyhow::Result<String> {
    let ssid = access_point_ssid_bytes(proxy).await?;
    Ok(String::from_utf8_lossy(&ssid).into_owned())
}

async fn access_point_ssid_bytes(proxy: &Proxy<'_>) -> anyhow::Result<Vec<u8>> {
    Ok(proxy.get_property("Ssid").await?)
}

async fn read_ip_addresses(connection: &Connection, device: &Proxy<'_>) -> Vec<String> {
    let Ok(config_path) = device.get_property::<OwnedObjectPath>("Ip4Config").await else {
        return Vec::new();
    };
    if config_path.as_str() == "/" {
        return Vec::new();
    }
    let Ok(config) = Proxy::new(
        connection,
        SERVICE,
        config_path.as_str(),
        "org.freedesktop.NetworkManager.IP4Config",
    )
    .await
    else {
        return Vec::new();
    };
    let Ok(addresses) = config
        .get_property::<Vec<HashMap<String, OwnedValue>>>("AddressData")
        .await
    else {
        return Vec::new();
    };
    addresses
        .into_iter()
        .filter_map(|mut address| {
            let value = address.remove("address")?;
            String::try_from(value).ok()
        })
        .collect()
}

fn read_carrier(interface: &str) -> bool {
    if !interface
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "_.-".contains(character))
    {
        return false;
    }
    std::fs::read_to_string(format!("/sys/class/net/{interface}/carrier"))
        .is_ok_and(|value| value.trim() == "1")
}

fn sysfs_overview() -> NetworkOverview {
    let mut overview = NetworkOverview::default();
    let Ok(entries) = std::fs::read_dir("/sys/class/net") else {
        return overview;
    };

    for entry in entries.flatten() {
        let interface_path = entry.path();
        let Some(interface) = interface_path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if interface == "lo" {
            continue;
        }

        if interface_path.join("wireless").exists() {
            overview.wifi_available = true;
        } else if interface_path.join("device").exists() && overview.ethernet_interface.is_none() {
            overview.ethernet_interface = Some(interface.to_string());
            overview.ethernet_carrier = read_carrier(interface);
        }
    }
    overview
}

fn connection_settings(
    ssid_bytes: &[u8],
    display_name: &str,
    password: Option<&str>,
) -> anyhow::Result<HashMap<String, HashMap<String, OwnedValue>>> {
    let mut settings = HashMap::new();

    let mut connection = HashMap::new();
    connection.insert("id".to_string(), string_value(display_name)?);
    connection.insert("type".to_string(), string_value("802-11-wireless")?);
    connection.insert("autoconnect".to_string(), OwnedValue::from(true));
    settings.insert("connection".to_string(), connection);

    let mut wireless = HashMap::new();
    let ssid_bytes = Array::from(ssid_bytes.to_vec());
    wireless.insert(
        "ssid".to_string(),
        OwnedValue::try_from(Value::new(ssid_bytes))?,
    );
    wireless.insert("mode".to_string(), string_value("infrastructure")?);
    if password.is_some() {
        wireless.insert(
            "security".to_string(),
            string_value("802-11-wireless-security")?,
        );
    }
    settings.insert("802-11-wireless".to_string(), wireless);

    if let Some(password) = password {
        if password.is_empty() {
            bail!("A password is required for this network")
        }
        let mut security = HashMap::new();
        security.insert("key-mgmt".to_string(), string_value("wpa-psk")?);
        security.insert("psk".to_string(), string_value(password)?);
        settings.insert("802-11-wireless-security".to_string(), security);
    }

    let mut ipv4 = HashMap::new();
    ipv4.insert("method".to_string(), string_value("auto")?);
    settings.insert("ipv4".to_string(), ipv4);

    let mut ipv6 = HashMap::new();
    ipv6.insert("method".to_string(), string_value("auto")?);
    settings.insert("ipv6".to_string(), ipv6);

    Ok(settings)
}

fn string_value(value: &str) -> anyhow::Result<OwnedValue> {
    let value = Value::new(value.to_string());
    OwnedValue::try_from(value).map_err(|error| anyhow!(error))
}
