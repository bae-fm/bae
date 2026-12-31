//! Discovery of Cast devices on the local network.
//!
//! `CastDiscovery` browses `_googlecast._tcp` and keeps a live list of
//! reachable devices in a `PublishedDevices`. Browsing is not always-on: the
//! cast controller starts it when a place that lists receivers opens and stops
//! it when the last one closes.

use std::collections::HashMap;
use std::net::IpAddr;

use bae_diagnostics::{Diagnostics, ReportedThread};
use bae_local_discovery::{ChangeSource, ServiceAdvert, ServiceBrowser, ServiceChange, Transport};
use bae_util::task_failure::caught_sync;
use tracing::{debug, warn};

use crate::renderer::discovery::RendererServiceType;
use crate::renderer::protocol_discovery::{
    instance_label, preferred_address, stated, Browse, ProtocolDiscovery,
};
use crate::renderer::published_devices::PublishedDevices;
use crate::renderer::{RendererConnection, RendererDevice};

/// Browses for Cast devices and publishes the current list as
/// [`RendererDevice`]s so the picker shows one merged list. Start and stop
/// with the picker's visibility; a stopped discovery holds no browse and no
/// reader thread.
pub(crate) type CastDiscovery = ProtocolDiscovery<CastBrowse>;

/// A live Cast browse: the network browse and the thread draining its changes.
pub(crate) struct CastBrowse {
    browser: ServiceBrowser,
    reader: ReportedThread,
}

impl Browse for CastBrowse {
    fn start(devices: &PublishedDevices, diagnostics: &Diagnostics) -> Option<Self> {
        let (browser, sources) = ServiceBrowser::start(
            "cast discovery",
            &[RendererServiceType::GoogleCast.service_type()],
            &Transport::local_network(),
            diagnostics,
        )
        .inspect_err(|error| warn!("cast discovery: failed to start: {error}"))
        .ok()?;
        let (_, changes) =
            sources.into_iter().next().expect("a started browse has a source for its one type");
        devices.clear();
        let reader_devices = devices.clone();
        let reader_diagnostics = diagnostics.clone();
        // A reader that panicked can no longer keep the list current, so the
        // list is emptied rather than left showing receivers it can't confirm.
        let panicked_devices = devices.clone();
        let reader = match diagnostics.spawn_thread_reported(
            "cast browse reader",
            move || run_browse(changes, reader_devices, reader_diagnostics),
            move |_| panicked_devices.clear(),
        ) {
            Ok(reader) => reader,
            Err(error) => {
                warn!("cast discovery: failed to start the browse reader thread: {error}");
                browser.stop();
                return None;
            }
        };
        Some(Self { browser, reader })
    }

    fn has_ended(&self) -> bool {
        self.browser.has_ended()
    }

    fn stop(self) {
        // Stopping the browse ends the changes, so the reader thread's loop
        // ends and it can be joined.
        self.browser.stop();
        self.reader.join();
    }
}

/// Drain the browse's changes, maintaining the device list keyed by service
/// fullname, and publish a de-duplicated snapshot on every change. Returns when
/// the browse stops. A change whose handling panics is reported and skipped;
/// the browse reads on.
fn run_browse(mut changes: ChangeSource, devices: PublishedDevices, diagnostics: Diagnostics) {
    // Keyed by service fullname (what a removal carries), so a device can be
    // dropped when it leaves.
    let mut by_fullname: HashMap<String, RendererDevice> = HashMap::new();
    while let Some(change) = changes() {
        let followed = caught_sync("follow a Cast advertisement", || {
            if apply_change(&mut by_fullname, change) {
                devices.publish(snapshot(&by_fullname));
            }
        });
        if let Err(bug) = followed {
            diagnostics.panicked(bug);
        }
    }
}

/// Apply one change to the device table: whether it changed.
fn apply_change(by_fullname: &mut HashMap<String, RendererDevice>, change: ServiceChange) -> bool {
    match change {
        ServiceChange::Resolved(advert) => match device_from_advert(&advert) {
            Some(device) => {
                by_fullname.insert(advert.fullname, device);
                true
            }
            None => {
                debug!("cast discovery: ignoring unusable service {}", advert.fullname);
                false
            }
        },
        ServiceChange::Removed { fullname } => by_fullname.remove(&fullname).is_some(),
    }
}

/// A stable, de-duplicated device list: one entry per device id (a device seen
/// on several addresses collapses to one), sorted by name for a stable UI.
fn snapshot(by_fullname: &HashMap<String, RendererDevice>) -> Vec<RendererDevice> {
    let mut devices = dedupe_by_id(by_fullname.values());
    crate::renderer::discovery::sort_for_picker(&mut devices);
    devices
}

/// One entry per device id: the same Cast device seen on several addresses or
/// service instances collapses to one. Shared with the device source the
/// controller's tests report services to.
pub(crate) fn dedupe_by_id<'a>(
    devices: impl Iterator<Item = &'a RendererDevice>,
) -> Vec<RendererDevice> {
    let mut by_id: HashMap<&str, RendererDevice> = HashMap::new();
    for device in devices {
        by_id.entry(&device.id).or_insert_with(|| device.clone());
    }
    by_id.into_values().collect()
}

/// Map a resolved service to a Cast [`RendererDevice`], through the pure
/// [`map_device`], which the tests drive directly.
pub(crate) fn device_from_advert(advert: &ServiceAdvert) -> Option<RendererDevice> {
    let txt = |key: &str| advert.txt.get(key).map(String::as_str);
    map_device(
        instance_name(&advert.fullname),
        advert.port,
        advert.addresses.iter().copied(),
        txt("id"),
        txt("fn"),
        txt("md"),
    )
}

/// Build a Cast [`RendererDevice`] from a service's fields, or `None` if it
/// lacks what's needed to reach and name it: a device id, and at least one
/// address. IPv4 is preferred — Cast receivers advertise it and the media
/// receiver fetches over IPv4 LAN. The name falls back to the service instance
/// label when a device advertises no `fn` value. Its model is the TXT `md`
/// record, when it states one.
pub(crate) fn map_device(
    instance: &str,
    port: u16,
    addresses: impl Iterator<Item = IpAddr>,
    id: Option<&str>,
    friendly_name: Option<&str>,
    model: Option<&str>,
) -> Option<RendererDevice> {
    let id = id.map(str::trim).filter(|id| !id.is_empty())?;
    let name =
        friendly_name.map(str::trim).filter(|n| !n.is_empty()).unwrap_or(instance).to_string();

    Some(RendererDevice {
        id: id.to_string(),
        name,
        model: stated(model),
        connection: RendererConnection::Cast { addr: preferred_address(addresses)?, port },
    })
}

/// The instance label of a service fullname (`"Living Room._googlecast._tcp.local."`
/// → `"Living Room"`), which is what a host browser reports directly.
pub(super) fn instance_name(fullname: &str) -> &str {
    instance_label(fullname, &["._googlecast"])
}
