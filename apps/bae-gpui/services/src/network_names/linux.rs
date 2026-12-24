//! The names NetworkManager gives the connections on the computer's network interfaces.

use std::collections::HashMap;

use ashpd::zbus::{
    self,
    proxy::{Builder, CacheProperties},
    Connection, OwnedObjectPath, Proxy,
};

const SERVICE: &str = "org.freedesktop.NetworkManager";
const MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const ACTIVE_CONNECTION: &str = "org.freedesktop.NetworkManager.Connection.Active";

/// The connection's name for each of `interfaces` that has one. A Linux computer may run without
/// NetworkManager, so an ask that fails leaves its interface without a name.
pub(super) async fn connection_names(interfaces: Vec<String>) -> HashMap<String, String> {
    match Connection::system().await {
        Ok(bus) => read_from(&bus, interfaces).await,
        Err(error) => {
            tracing::debug!(%error, "no system bus to ask for network names");
            HashMap::new()
        }
    }
}

async fn read_from(bus: &Connection, interfaces: Vec<String>) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for interface in interfaces {
        match connection_name(bus, &interface).await {
            Ok(Some(name)) => {
                names.insert(interface, name);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(%error, interface, "NetworkManager gave no connection name");
            }
        }
    }
    names
}

/// The name of the connection that is up on `interface`; none when no connection is.
async fn connection_name(bus: &Connection, interface: &str) -> zbus::Result<Option<String>> {
    let manager = object(bus, MANAGER_PATH.try_into()?, SERVICE).await?;
    let device: OwnedObjectPath = manager.call("GetDeviceByIpIface", &(interface,)).await?;
    let device = object(bus, device, DEVICE).await?;
    let connection: OwnedObjectPath = device.get_property("ActiveConnection").await?;
    // NetworkManager answers "/" for no connection.
    if connection.as_str() == "/" {
        return Ok(None);
    }
    let connection = object(bus, connection, ACTIVE_CONNECTION).await?;
    connection.get_property("Id").await.map(Some)
}

/// One of NetworkManager's objects, whose properties each ask reads afresh.
async fn object(
    bus: &Connection,
    path: OwnedObjectPath,
    interface: &'static str,
) -> zbus::Result<Proxy<'static>> {
    Builder::<Proxy<'static>>::new(bus)
        .destination(SERVICE)
        .path(path)
        .interface(interface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
