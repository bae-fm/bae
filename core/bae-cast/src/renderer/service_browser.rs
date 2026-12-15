//! The network browse Cast and AirPlay discovery read their services from: the
//! transport chosen when bae is built (see [`crate::renderer::advert`]).

// A live browse of some service types, which reports each type's changes
// through its own `ChangeSource`. Both transports offer
// `start(label, types, diagnostics)`, which is `None` when no type could start
// (the transport has logged why and released what it took), and `stop(label)`,
// after which every source ends, so the threads reading them can be joined.
#[cfg(system_bonjour)]
pub(crate) use crate::renderer::bonjour::BonjourBrowse as ServiceBrowser;
#[cfg(not(system_bonjour))]
pub(crate) use mdns::MdnsBrowse as ServiceBrowser;

#[cfg(not(system_bonjour))]
mod mdns {
    use bae_diagnostics::Diagnostics;
    use mdns_sd::ServiceDaemon;
    use tracing::{debug, warn};

    use crate::renderer::advert::{ChangeSource, ServiceChange};
    use crate::renderer::discovery::RendererServiceType;

    /// bae's own mDNS browse: one daemon, with a browse for each service type.
    pub(crate) struct MdnsBrowse {
        daemon: ServiceDaemon,
    }

    impl MdnsBrowse {
        #[expect(
            clippy::disallowed_methods,
            reason = "this is the browse of the real network, which no test builds: tests report receivers through RendererDiscovery::reported"
        )]
        pub(crate) fn start(
            label: &str,
            types: &[RendererServiceType],
            _diagnostics: &Diagnostics,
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

        /// bae's own browse ends only when it is stopped.
        pub(crate) fn has_ended(&self) -> bool {
            false
        }

        /// Shutting the daemon down closes each event channel, so each source
        /// ends.
        pub(crate) fn stop(self, label: &str) {
            if let Err(e) = self.daemon.shutdown() {
                warn!("{label}: mDNS daemon shutdown failed: {e}");
            }
        }
    }
}
