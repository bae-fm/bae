use std::collections::HashMap;

use ashpd::zbus::{self, connection::Builder, fdo, OwnedObjectPath};

use super::*;
use crate::private_bus::PrivateBus;

const WIRELESS_DEVICE: &str = "/org/freedesktop/NetworkManager/Devices/1";
const IDLE_DEVICE: &str = "/org/freedesktop/NetworkManager/Devices/2";
const WIRELESS_CONNECTION: &str = "/org/freedesktop/NetworkManager/ActiveConnection/1";

fn path(path: &str) -> OwnedObjectPath {
    path.try_into().unwrap()
}

struct Manager;

#[zbus::interface(name = "org.freedesktop.NetworkManager", crate = "ashpd::zbus")]
impl Manager {
    fn get_device_by_ip_iface(&self, interface: &str) -> fdo::Result<OwnedObjectPath> {
        match interface {
            "wlan0" => Ok(path(WIRELESS_DEVICE)),
            "eth0" => Ok(path(IDLE_DEVICE)),
            _ => Err(fdo::Error::Failed("no such device".to_owned())),
        }
    }
}

struct Device {
    active_connection: &'static str,
}

#[zbus::interface(name = "org.freedesktop.NetworkManager.Device", crate = "ashpd::zbus")]
impl Device {
    #[zbus(property)]
    fn active_connection(&self) -> OwnedObjectPath {
        path(self.active_connection)
    }
}

struct ActiveConnection;

#[zbus::interface(name = "org.freedesktop.NetworkManager.Connection.Active", crate = "ashpd::zbus")]
impl ActiveConnection {
    #[zbus(property)]
    fn id(&self) -> String {
        "Home Wi-Fi".to_owned()
    }
}

#[test]
fn an_interface_takes_the_name_of_the_connection_on_it() {
    let (_bus, address) = PrivateBus::start();
    zbus::block_on(async {
        let _network_manager = Builder::address(address.as_str())
            .name(SERVICE)
            .serve_at(MANAGER_PATH, Manager)
            .serve_at(WIRELESS_DEVICE, Device { active_connection: WIRELESS_CONNECTION })
            .serve_at(IDLE_DEVICE, Device { active_connection: "/" })
            .serve_at(WIRELESS_CONNECTION, ActiveConnection)
            .build()
            .await
            .unwrap();
        let bus = Builder::address(address.as_str()).build().await.unwrap();

        // An interface with no connection up, and one NetworkManager does not know, get no name.
        let interfaces = ["wlan0", "eth0", "tun0"].map(str::to_owned).to_vec();
        assert_eq!(
            read_from(&bus, interfaces).await,
            HashMap::from([("wlan0".to_owned(), "Home Wi-Fi".to_owned())]),
        );
    });
}
