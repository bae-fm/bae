use bae_bridge_settings::BridgeSubsonicNotRunning;

use crate::strings::Strings;

pub trait SubsonicNotRunningWords {
    fn line(&self, strings: &Strings, network_name: impl FnOnce(&str) -> Option<String>) -> String;
}

impl SubsonicNotRunningWords for BridgeSubsonicNotRunning {
    fn line(&self, strings: &Strings, network_name: impl FnOnce(&str) -> Option<String>) -> String {
        match self {
            Self::MissingUsername => {
                text!(strings, Localizable, "The server needs a username to start.").into_owned()
            }
            Self::MissingPassword => {
                text!(strings, Localizable, "The server needs a password to start.").into_owned()
            }
            Self::PortOutOfRange => {
                text!(strings, Localizable, "Use a number from 1 to 65535").into_owned()
            }
            Self::PortTaken => {
                text!(strings, Localizable, "Another app is using this port").into_owned()
            }
            Self::NetworkGone { interface } => {
                let name = network_name(interface).unwrap_or_else(|| interface.clone());
                text!(strings, Localizable, "%@ is not connected", name).into_owned()
            }
            Self::Failed { detail } => detail.clone(),
        }
    }
}
