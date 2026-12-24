//! What to call the computer's network interfaces.

use std::{collections::HashMap, rc::Rc};

use gpui::{App, Task};

#[cfg(target_os = "linux")]
mod linux;

/// The name to show for each network interface: on Linux the name of the connection on it, where
/// NetworkManager has one. Core names a Windows interface as the person knows it.
#[derive(Debug, Default)]
pub struct NetworkNames(HashMap<String, String>);

impl NetworkNames {
    /// The names of `interfaces` as the system has them now.
    #[cfg(target_os = "linux")]
    pub async fn read(interfaces: Vec<String>) -> Self {
        Self(linux::connection_names(interfaces).await)
    }

    /// The names of `interfaces` as the system has them now.
    #[cfg(not(target_os = "linux"))]
    pub async fn read(_interfaces: Vec<String>) -> Self {
        Self::default()
    }

    /// What to call `interface`: its own name where the system gave no other.
    pub fn name<'a>(&'a self, interface: &'a str) -> &'a str {
        self.0.get(interface).map_or(interface, String::as_str)
    }
}

impl FromIterator<(String, String)> for NetworkNames {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(names: T) -> Self {
        Self(names.into_iter().collect())
    }
}

/// Reads the names of these interfaces off the UI thread.
pub type ReadNetworkNames = Rc<dyn Fn(Vec<String>, &App) -> Task<NetworkNames>>;
