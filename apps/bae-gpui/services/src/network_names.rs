//! What to call the computer's network interfaces.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use gpui::{App, Context, Task};

#[cfg(target_os = "linux")]
mod linux;

/// The name to show for each network interface: on Linux the name of the connection on it, where
/// NetworkManager has one. Core names a Windows interface as the person knows it.
#[derive(Debug, Default)]
pub struct NetworkNames(pub HashMap<String, String>);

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

/// Reads the names of these interfaces off the UI thread.
pub type ReadNetworkNames = Rc<dyn Fn(Vec<String>, &App) -> Task<NetworkNames>>;

/// The network names a view shows, read again when what the view asks about changes.
pub struct NetworkNamesRead<A> {
    read: ReadNetworkNames,
    /// What the names were last asked for.
    asked: A,
    /// The names the latest answered read gave.
    names: NetworkNames,
    /// The latest read, which replaces an earlier one.
    reading: Task<()>,
}

impl<A: Default + PartialEq + 'static> NetworkNamesRead<A> {
    pub fn new(read: ReadNetworkNames) -> Self {
        Self { read, asked: A::default(), names: NetworkNames::default(), reading: Task::ready(()) }
    }

    /// Reads the names of `interfaces` and drops an earlier read, unless `asked` is what was last
    /// asked for.
    pub fn ask(&mut self, asked: A, interfaces: Vec<String>, cx: &mut Context<Self>) {
        if self.asked == asked {
            return;
        }
        self.asked = asked;
        if interfaces.is_empty() {
            self.reading = Task::ready(());
            return;
        }
        let read = (self.read)(interfaces, cx);
        self.reading = cx.spawn(async move |this, cx| {
            let names = read.await;
            // This value keeps the task, so it lives while the task runs.
            this.update_unless_released(cx, |this, cx| {
                this.names = names;
                cx.notify();
            });
        });
    }

    /// What to call `interface`, as [`NetworkNames::name`] says.
    pub fn name<'a>(&'a self, interface: &'a str) -> &'a str {
        self.names.name(interface)
    }
}
