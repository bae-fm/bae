//! The network browse Cast and AirPlay discovery read their services from: the
//! transport chosen when bae is built (see [`crate::renderer::advert`]).

use crate::renderer::advert::ChangeSource;
use crate::renderer::discovery::RendererServiceType;

/// A live browse of some service types, which reports each type's changes
/// through its own [`ChangeSource`].
pub(crate) struct ServiceBrowser(Transport);

/// What a started browse hands back: the browse, and one source for each
/// service type that started.
pub(crate) type StartedBrowse = (ServiceBrowser, Vec<(RendererServiceType, ChangeSource)>);

impl ServiceBrowser {
    /// Browse `types`. `None` when no type could start: the transport has logged
    /// why under `label` and released what it took.
    pub(crate) fn start(label: &str, types: &[RendererServiceType]) -> Option<StartedBrowse> {
        let (transport, sources) = Transport::start(label, types)?;
        Some((Self(transport), sources))
    }

    /// Stop browsing. Every source then ends, so the threads reading them can
    /// be joined.
    pub(crate) fn stop(self, label: &str) {
        self.0.stop(label);
    }
}

#[cfg(system_bonjour)]
type Transport = crate::renderer::bonjour::BonjourBrowse;

#[cfg(not(system_bonjour))]
type Transport = mdns::MdnsBrowse;

#[cfg(not(system_bonjour))]
mod mdns {
    use mdns_sd::ServiceDaemon;
    use tracing::{debug, warn};

    use crate::renderer::advert::{ChangeSource, ServiceChange};
    use crate::renderer::discovery::RendererServiceType;

    /// bae's own mDNS browse: one daemon, with a browse for each service type.
    pub(super) struct MdnsBrowse {
        daemon: ServiceDaemon,
    }

    impl MdnsBrowse {
        #[expect(
            clippy::disallowed_methods,
            reason = "this is the browse of the real network, which no test builds: tests report receivers through RendererDiscovery::reported"
        )]
        pub(super) fn start(
            label: &str,
            types: &[RendererServiceType],
        ) -> Option<(Self, Vec<(RendererServiceType, ChangeSource)>)> {
            let daemon = match ServiceDaemon::new() {
                Ok(daemon) => daemon,
                Err(e) => {
                    warn!("{label}: failed to start mDNS daemon: {e}");
                    return None;
                }
            };
            let mut sources: Vec<(RendererServiceType, ChangeSource)> = Vec::new();
            for service_type in types {
                let mdns_type = service_type.mdns_service_type();
                match daemon.browse(mdns_type) {
                    Ok(events) => {
                        let source: ChangeSource = Box::new(move || loop {
                            // Events that make no change are skipped, so a call
                            // returns only a change or the end of the browse.
                            let event = events.recv().ok()?;
                            if let Some(change) = ServiceChange::from_mdns(event) {
                                return Some(change);
                            }
                        });
                        sources.push((*service_type, source));
                    }
                    Err(e) => warn!("{label}: failed to browse {mdns_type}: {e}"),
                }
            }
            if sources.is_empty() {
                if let Err(e) = daemon.shutdown() {
                    debug!("{label}: mDNS daemon shutdown after browse failures: {e}");
                }
                return None;
            }
            Some((Self { daemon }, sources))
        }

        /// Shutting the daemon down closes each event channel, so each source
        /// ends.
        pub(super) fn stop(self, label: &str) {
            if let Err(e) = self.daemon.shutdown() {
                warn!("{label}: mDNS daemon shutdown failed: {e}");
            }
        }
    }
}
