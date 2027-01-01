/// A network to choose to listen on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNetworkChoice {
    /// The interface's BSD name.
    pub interface: String,
    /// Its IPv4 address; none when it is the network chosen and has none now.
    pub address: Option<String>,
}

#[cfg(desktop)]
impl BridgeNetworkChoice {
    pub fn from_core(choice: bae_networks::NetworkChoice) -> Self {
        let bae_networks::NetworkChoice { interface, address } = choice;
        Self { interface, address: address.map(|address| address.to_string()) }
    }
}
