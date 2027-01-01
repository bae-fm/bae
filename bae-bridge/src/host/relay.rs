//! bae's relay, which the host gives each library it builds: with it a device
//! reaches the computer that keeps a library where no address of the computer
//! answers.

use super::*;

/// The domain name of bae's relay. None while no relay runs: no library then uses
/// one, and the apps hear that there is none.
#[cfg(feature = "oauth-providers")]
const NAME: Option<&str> = None;

/// The relay of this build. baeium has none, and compiles no address of one.
pub(super) fn of_build() -> Option<coven::Relay> {
    #[cfg(feature = "oauth-providers")]
    {
        NAME.map(|name| coven::Relay::named(name.parse().expect("the relay has a domain name")))
    }
    #[cfg(not(feature = "oauth-providers"))]
    {
        None
    }
}

impl BridgeHost {
    /// `builder` with the relay where this build has one, and with the phone's key
    /// where this is a phone.
    pub(super) fn at_relay(&self, builder: coven::CovenBuilder) -> coven::CovenBuilder {
        let Some(relay) = &self.relay else { return builder };
        let builder = builder.relay(relay.clone());
        #[cfg(all(feature = "oauth-providers", not(desktop)))]
        let builder = match self.phone_key.lock().expect(HOST_LOCK).clone() {
            Some(key) => builder.vouching_key(key),
            None => {
                // The phone then vouches for no computer, and nothing else says why.
                let missing = "the app opened a library before it called set_phone_attester";
                let operation = "have this phone vouch for computers at the relay";
                self.diagnostics.report_bug(operation, &bae_diagnostics::LocalDetail(missing));
                builder
            }
        };
        builder
    }
}
