//! Casting: the device protocols, device discovery, and the cast session's
//! server the receiver fetches audio from, with the URL providers that mint
//! its media links.
//!
//! The cast *session* lives in bae-playback's service (cast is a renderer
//! behind the one queue), which drives a device only through the interfaces it
//! defines: a Cast or UPnP device as a `RendererLink`, an AirPlay receiver as
//! an `AirPlaySink`. This crate owns everything behind them: the Google Cast
//! (`cast`), UPnP (`dlna`) and AirPlay (`airplay`) wires, discovering
//! devices ([`renderer`]), serving audio over HTTP with a per-session
//! credential, and turning a device id into a connected channel or sink that it
//! hands the service.
//!
//! It is its own crate because playback must not depend on HTTP serving:
//! bae-playback holds the renderer session, and this crate's session server
//! serves the audio through bae-audio-http. The composition root builds one
//! [`CastController`] as it opens a library, on desktop and both mobile
//! platforms, and closes it as it closes the library.

mod airplay;
mod airplay_cast;
mod cast;
mod cast_error;
mod dlna;
pub mod renderer;
mod session_server;
#[cfg(test)]
mod test_library;
#[cfg(test)]
mod test_support;

/// The longest position or duration a receiver may state: a year. A receiver
/// stating more, a negative time or one that isn't a number is not stating a
/// time, and its status carries none.
pub(crate) const LONGEST_RECEIVER_TIME: Duration = Duration::from_secs(366 * 24 * 60 * 60);

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use bae_diagnostics::{lock_or_crash, CategorizedError, Diagnostics, ReportedTask, Unfinished};
use bae_members::Membership;
use bae_playback::renderer::{
    BrowsingFor, CastOutput, CastPicker, CastStartError, CodePrompt, RendererFlavor, RendererLink,
    RendererMediaSource,
};
use bae_playback::{PlaybackHandle, PlaybackProgress, RemotePlayback};
use bae_records::Records;
use bae_store::live_query::LiveValues;
use bae_store::Store;
use bae_track_audio::TrackStreams;
use bae_util::task_failure::{caught, caught_sync, TaskFailed};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

use airplay::owner_wait::{ReplyTimer, SocketTimer};
use airplay::receiver_socket::ReceiverStop;
use cast::{CastChannel, CastClient};
use cast_error::CastError;
use dlna::DlnaChannel;
#[cfg(test)]
use renderer::discovery::reported::ReportedRenderer;
#[cfg(test)]
use renderer::discovery::RendererServiceType;
use renderer::{RendererConnection, RendererDevice, RendererDiscovery};
use session_server::{ServingNetwork, SessionServer};

/// Owns everything casting needs: device discovery and the session server
/// (lazily started on the first cast, stopped when casting ends). A background
/// task follows the playback service's remote-output status to keep the server
/// lifecycle in step with it — including a receiver-side end the service detects
/// on its own.
///
/// The whole of it is gated on the library's `cast_enabled` setting, which the
/// controller reads from the preferences row at each entry point rather than
/// mirroring: while casting is off nothing browses the network and no session
/// can start. A watcher follows the row and applies a change to the running
/// machinery. [`Self::close`] ends all of it.
pub struct CastController {
    runtime: Handle,
    /// Casting's background tasks, started by [`Self::start_task`], or `None`
    /// once the controller is closed. Dropping the controller aborts them;
    /// none holds the controller strongly, so nothing keeps it alive.
    tasks: Mutex<Option<Vec<ReportedTask>>>,
    /// Playback, which a cast moves to a receiver.
    playback: PlaybackHandle,
    /// The cast picker's list, which lists the receivers.
    cast_picker: CastPicker,
    /// The library's store, which the preferences row that turns casting on
    /// is read from.
    store: Store,
    /// The library's members and devices, which name this device to an
    /// AirPlay receiver.
    membership: Membership,
    /// The library's records, which the session server reads each track's
    /// audio and each cover from.
    records: Records,
    /// The budget of open files the session server reads a cover within.
    files: coven::FileBudget,
    /// The streams the session server serves each track through.
    track_streams: TrackStreams,
    /// Where the picker's devices come from: bae's own browsing, or in tests
    /// the services a test reports. The picker reads
    /// them from the library's `cast_receiver` table, which the device list
    /// writer keeps.
    discovery: Mutex<RendererDiscovery>,
    /// The places open that list receivers. Named, not counted, so a second
    /// start or stop from one place changes nothing. Changed before the
    /// setting is read, and checked under the discovery lock, so a stop that
    /// comes while the read is out is never undone.
    browsing_asked: Mutex<HashSet<BrowsingFor>>,
    /// Held across one decision on whether to browse, setting read included,
    /// so the decision made last is made on the last change.
    browsing_decision: tokio::sync::Mutex<()>,
    /// The number of the last cast or stop asked for, or `None` once casting
    /// is closing ([`Self::end_receiver_waits`]). A cast is known by the
    /// number its ask made, and moves playback only while that is still the
    /// one here: stopping casting, turning it off, another cast or the close
    /// calls it off. Playback is told of a cast or a stop under this
    /// channel's lock, so it hears them in the order they were asked.
    asked: tokio::sync::watch::Sender<Option<u64>>,
    /// The session server, once a cast has started one.
    server: Arc<Mutex<Option<SessionServer>>>,
    /// Where that server listens.
    serving: ServingNetwork,
    /// Where an AirPlay session's ids, and the identifier bae pairs with a
    /// receiver as, come from.
    ids: coven::IdSourceRef,
    /// This device's keychain entries, which keep its pairings with AirPlay
    /// receivers for every library on it.
    device_secrets: coven::Coven,
    /// What casting's background work — the server, the watchers, the
    /// discovery readers and the AirPlay stream threads — runs under, so a
    /// panic in it ends what it served.
    diagnostics: Diagnostics,
    /// How a wait for an AirPlay receiver's reply to bae's first request is
    /// bounded.
    reply_timer: Arc<dyn ReplyTimer>,
    /// Makes the connections to AirPlay receivers, whose waits
    /// [`Self::end_receiver_waits`] ends.
    receiver_stop: ReceiverStop,
    /// The `cast_enabled` value the setting watcher last finished applying, so
    /// a test can wait for the watcher to act on a change it wrote.
    #[cfg(test)]
    setting_applied: tokio::sync::watch::Sender<Option<bool>>,
    /// How many asks to browse have been decided, so a test can wait for
    /// the one it made.
    #[cfg(test)]
    browsing_decided: tokio::sync::watch::Sender<u64>,
}

/// A controller no one holds ends its tasks and its session server with it.
impl Drop for CastController {
    fn drop(&mut self) {
        let tasks = self.tasks.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner);
        for task in tasks.take().into_iter().flatten() {
            task.abort();
        }
        let server = self.server.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(server) = &*server {
            server.cancel();
        }
    }
}

impl CastController {
    /// Build the controller over a host's device source and start the background
    /// tasks it needs: the device-list writer that lists the devices for the picker,
    /// the follower that tracks the playback service's session status, and the
    /// watcher that applies the `cast_enabled` setting. `device_secrets` is
    /// where this device keeps its pairings with AirPlay receivers.
    pub fn start(
        playback: PlaybackHandle,
        cast_picker: CastPicker,
        store: Store,
        membership: Membership,
        records: Records,
        files: coven::FileBudget,
        track_streams: TrackStreams,
        runtime: Handle,
        discovery: RendererDiscovery,
        ids: coven::IdSourceRef,
        device_secrets: coven::Coven,
        diagnostics: Diagnostics,
    ) -> Arc<Self> {
        Self::start_serving_on(
            playback,
            cast_picker,
            store,
            membership,
            records,
            files,
            track_streams,
            runtime,
            discovery,
            ServingNetwork::Lan,
            ids,
            device_secrets,
            diagnostics,
            Arc::new(SocketTimer),
        )
    }

    /// [`Self::start`], with the session server on `serving`.
    fn start_serving_on(
        playback: PlaybackHandle,
        cast_picker: CastPicker,
        store: Store,
        membership: Membership,
        records: Records,
        files: coven::FileBudget,
        track_streams: TrackStreams,
        runtime: Handle,
        discovery: RendererDiscovery,
        serving: ServingNetwork,
        ids: coven::IdSourceRef,
        device_secrets: coven::Coven,
        diagnostics: Diagnostics,
        reply_timer: Arc<dyn ReplyTimer>,
    ) -> Arc<Self> {
        let receivers = discovery.subscribe();
        let controller = Arc::new(Self {
            runtime: runtime.clone(),
            tasks: Mutex::new(Some(Vec::new())),
            playback,
            cast_picker,
            store,
            membership,
            records,
            files,
            track_streams,
            discovery: Mutex::new(discovery),
            browsing_asked: Mutex::new(HashSet::new()),
            browsing_decision: tokio::sync::Mutex::new(()),
            asked: tokio::sync::watch::Sender::new(Some(0)),
            server: Arc::new(Mutex::new(None)),
            serving,
            ids,
            device_secrets,
            diagnostics,
            reply_timer,
            receiver_stop: ReceiverStop::new(),
            #[cfg(test)]
            setting_applied: tokio::sync::watch::Sender::new(None),
            #[cfg(test)]
            browsing_decided: tokio::sync::watch::Sender::new(0),
        });
        controller.spawn_device_list_writer(receivers);
        controller.spawn_status_follower();
        controller.spawn_setting_watcher();
        controller
    }

    /// List the devices for the picker: the merged list as it stands, then
    /// again after each change to any source's list, each a write of the
    /// whole list. One task writes them all, in order, so an older merge never
    /// lands after a newer one; changes that arrive while a write runs are
    /// merged into the next. A panic merging the lists is reported, and so is
    /// a write that fails; the next change is merged and written again. The
    /// writer ends once every source has.
    fn spawn_device_list_writer(self: &Arc<Self>, sources: Vec<crate::renderer::DeviceListWatch>) {
        let (changed, mut changes) = tokio::sync::mpsc::unbounded_channel();
        for mut source in sources {
            let changed = changed.clone();
            self.start_task(async move {
                while source.changed().await.is_ok() {
                    if changed.send(()).is_err() {
                        return;
                    }
                }
            });
        }
        drop(changed);
        let controller = Arc::downgrade(self);
        self.start_task(async move {
            loop {
                {
                    // Held only while a list is written, so the controller
                    // can end between changes.
                    let Some(controller) = controller.upgrade() else {
                        return;
                    };
                    let merged = controller.with_discovery(|discovery| {
                        caught_sync("merge the cast device lists", || discovery.devices())
                    });
                    match merged {
                        Ok(merged) => {
                            let listed = merged.iter().map(RendererDevice::receiver).collect();
                            if let Err(error) = controller.cast_picker.show(listed).await {
                                controller
                                    .diagnostics
                                    .report_failure("list the cast receivers", &error);
                            }
                        }
                        Err(bug) => {
                            controller.diagnostics.panicked(bug);
                        }
                    }
                }
                if changes.recv().await.is_none() {
                    return;
                }
                while changes.try_recv().is_ok() {}
            }
        });
    }

    /// Follow the library's `cast_enabled` setting: each change decides
    /// browsing again, and turning casting off also ends any session in flight,
    /// so the machinery is idle rather than merely hidden. Turning it on browses
    /// only for a place still open. A panic applying one change is reported, and
    /// the next change is applied.
    fn spawn_setting_watcher(self: &Arc<Self>) {
        let setting = LiveValues::new(
            bae_preferences::subscribe_preferences(&self.store)
                .process(|prefs| Ok(prefs.cast_enabled)),
            // The watcher ends as its task is aborted, so nothing else ends
            // the query.
            CancellationToken::new(),
            self.diagnostics.bug_sink(),
            self.store.undelivered_changes(),
        );
        let controller = Arc::downgrade(self);
        self.start_task(async move {
            let mut was_enabled = None;
            loop {
                match setting.next().await {
                    Ok(enabled) => {
                        // Held only while a change is applied, so the
                        // controller can end while the watcher waits.
                        let Some(controller) = controller.upgrade() else {
                            break;
                        };
                        let turned_off = was_enabled == Some(true) && !enabled;
                        was_enabled = Some(enabled);
                        let applied = caught("apply the casting setting", async {
                            controller.decide_browsing().await;
                            if turned_off {
                                controller.stop_casting();
                            }
                        })
                        .await;
                        if let Err(bug) = applied {
                            controller.diagnostics.panicked(bug);
                        }
                        #[cfg(test)]
                        controller.setting_applied.send_replace(Some(enabled));
                    }
                    Err(bae_store::live_query::LiveQueryError::Query(error)) => {
                        warn!("couldn't read whether casting is on: {error}");
                    }
                    Err(bae_store::live_query::LiveQueryError::Cancelled) => {
                        debug!("cast setting watcher stopped: the library closed, or its read ended on a bug");
                        break;
                    }
                }
            }
        });
    }

    /// Follow the playback service's remote-output status and stop the session
    /// server once casting ends (a user stop or a receiver-side end the service
    /// surfaced on its own). A panic stopping it is reported, and the next end
    /// is followed.
    fn spawn_status_follower(&self) {
        let mut progress = self.playback.subscribe_progress();
        let slot = self.server.clone();
        let diagnostics = self.diagnostics.clone();
        self.start_task(async move {
            while let Some(event) = progress.recv().await {
                let PlaybackProgress::RemoteStatusChanged {
                    remote: RemotePlayback::Local | RemotePlayback::Ended { .. },
                } = event
                else {
                    continue;
                };
                let stopped = caught("stop the cast server", async {
                    // Take the server out under the lock, then stop it off the
                    // lock (its shutdown awaits).
                    let server = slot.lock().unwrap().take();
                    if let Some(server) = server {
                        server.stop().await;
                    }
                })
                .await;
                if let Err(bug) = stopped {
                    diagnostics.panicked(bug);
                }
            }
        });
    }

    /// Start `task` on the runtime in the controller's set, its panic
    /// reported as it happens. Tasks that ended since the last start leave
    /// the set here. A closed controller starts none.
    fn start_task(&self, task: impl std::future::Future<Output = ()> + Send + 'static) {
        let mut tasks = lock_or_crash(&self.diagnostics, "the casting tasks", &self.tasks);
        let Some(tasks) = tasks.as_mut() else {
            debug!("casting is closed, so a casting task does not start");
            return;
        };
        tasks.retain(|task| !task.is_finished());
        // Each task catches the panic of each step it takes; a panic outside
        // them ends that task, which the report is all there is to say of.
        tasks.push(self.diagnostics.spawn_reported(&self.runtime, "a casting task", task, |_| {}));
    }

    /// Act on the device sources. A panic while they were held may have left
    /// a browse partway through starting or stopping, holding a daemon,
    /// socket or thread nothing tracks: casting can't go on from that.
    fn with_discovery<T>(&self, act: impl FnOnce(&mut RendererDiscovery) -> T) -> T {
        act(&mut lock_or_crash(&self.diagnostics, "the cast device sources", &self.discovery))
    }

    /// Whether the library has casting turned on, read from the preferences
    /// row on demand: the row is the one authority, so there is no copy here
    /// to fall out of step with it.
    async fn enabled(&self) -> Result<bool, CastError> {
        Ok(bae_preferences::preferences(&self.store)
            .await
            .map_err(CastError::Setting)?
            .cast_enabled)
    }

    /// The places open that list receivers.
    fn browsing_asked(&self) -> MutexGuard<'_, HashSet<BrowsingFor>> {
        lock_or_crash(&self.diagnostics, "the places asking to browse", &self.browsing_asked)
    }

    /// Browse exactly while a place asks and casting is on. The setting is the
    /// gate that keeps the network quiet, not what a place shows, and every
    /// change to either decides again. Decisions run one at a time, each on a
    /// fresh read, so one read before a change can't land after the decision
    /// that change made.
    async fn decide_browsing(&self) {
        let _turn = self.browsing_decision.lock().await;
        let enabled = match self.enabled().await {
            Ok(enabled) => enabled,
            Err(error) => {
                warn!("nothing browses: {error}");
                false
            }
        };
        self.with_discovery(|discovery| {
            if enabled && !self.browsing_asked().is_empty() {
                discovery.start(&self.diagnostics);
            } else {
                discovery.stop();
            }
        });
    }

    /// Take a renderer service a test reports, as a host's browser would
    /// resolve it. The device source ignores it while bae is not browsing,
    /// which it never is while casting is off.
    #[cfg(test)]
    pub fn renderer_found(&self, service: ReportedRenderer) {
        // Mapping a service runs over a TXT record as a network would hand
        // it over; one that panics is reported and skipped, and the panic
        // stays inside the lock's hold, so it poisons nothing.
        let reported = self.with_discovery(|discovery| {
            caught_sync("take a reported renderer", || discovery.report(service))
        });
        if let Err(bug) = reported {
            self.diagnostics.panicked(bug);
        }
    }

    /// Drop a renderer service a test reported.
    #[cfg(test)]
    pub fn renderer_lost(&self, service_type: RendererServiceType, instance_name: &str) {
        self.with_discovery(|discovery| discovery.forget(service_type, instance_name));
    }

    /// The current merged device list — Cast, UPnP, and AirPlay devices in one
    /// list, sorted by name for a stable picker.
    fn devices(&self) -> Vec<RendererDevice> {
        self.with_discovery(|discovery| discovery.devices())
    }

    /// Play to the device named by `device_id`: build its control channel from
    /// the device's connection (Cast or UPnP), ensure the session server is
    /// serving, and hand the playback service the channel plus the media source
    /// the device fetches each track through. An AirPlay receiver that wants
    /// a PIN or a password gets the code the person enters into `prompt`.
    /// Calls off the cast asked for before it; stopping casting, turning it
    /// off, closing it or a newer cast calls this one off while it connects,
    /// which drops a prompt still waiting, and it ends with
    /// [`CastError::CalledOff`] without moving playback, even when its
    /// connection failed as it was called off. A closing controller calls
    /// every cast off.
    async fn cast_to(&self, device_id: &str, prompt: Arc<dyn CodePrompt>) -> Result<(), CastError> {
        let mut asked = self.asked.subscribe();
        let mut number = None;
        self.asked.send_modify(|last| {
            if let Some(last) = last {
                *last += 1;
                number = Some(*last);
            }
        });
        // A closing controller gives a cast no number.
        let Some(number) = number else {
            return Err(CastError::CalledOff);
        };
        tokio::select! {
            biased;
            _ = asked.wait_for(|last| *last != Some(number)) => Err(CastError::CalledOff),
            started = self.connect_and_hand_over(device_id, number, prompt) => {
                // What calls a cast off can also fail its connection, both
                // after this poll of the select read `asked` and before it
                // polled the connection: such a cast ends as called off.
                started.map_err(|error| {
                    if *self.asked.borrow() == Some(number) {
                        return error;
                    }
                    debug!("a cast that was called off also failed: {error}");
                    CastError::CalledOff
                })
            }
        }
    }

    /// Move playback with `hand_over` while cast `number` is still the last
    /// thing asked for.
    fn hand_over(&self, number: u64, hand_over: impl FnOnce()) -> Result<(), CastError> {
        let mut handed = false;
        self.asked.send_if_modified(|last| {
            if *last == Some(number) {
                hand_over();
                handed = true;
            }
            false
        });
        if handed {
            Ok(())
        } else {
            Err(CastError::CalledOff)
        }
    }

    async fn connect_and_hand_over(
        &self,
        device_id: &str,
        number: u64,
        prompt: Arc<dyn CodePrompt>,
    ) -> Result<(), CastError> {
        if !self.enabled().await? {
            return Err(CastError::Disabled);
        }
        let device = self
            .devices()
            .into_iter()
            .find(|device| device.id == device_id)
            .ok_or(CastError::DeviceNotFound)?;

        // AirPlay is not a fetch-a-URL renderer.
        if let RendererConnection::AirPlay { addr, port, capabilities } = &device.connection {
            return self
                .play_on_airplay(device.receiver(), *addr, *port, capabilities, prompt, number)
                .await;
        }

        self.start_fetch_renderer(device, number).await
    }

    /// Build the control channel for a device, and name its flavor, which
    /// decides what it is served. Cast connects over the network (run off the runtime so it
    /// never stalls a runtime thread); UPnP has no handshake — each SOAP action
    /// is its own request.
    async fn start_fetch_renderer(
        &self,
        device: RendererDevice,
        number: u64,
    ) -> Result<(), CastError> {
        let (link, flavor): (RendererLink, RendererFlavor) = match &device.connection {
            RendererConnection::Cast { addr, port } => {
                let (addr, port) = (*addr, *port);
                // The connect runs to its end on the runtime even when this cast
                // is called off meanwhile; its client is then dropped, which
                // closes it.
                let (diagnostics, runtime) = (self.diagnostics.clone(), self.runtime.clone());
                let connecting = self.diagnostics.spawn_ending(
                    &self.runtime,
                    "connect to the Cast device",
                    async move { CastClient::connect(addr, port, &diagnostics, &runtime).await },
                    |ended| ended,
                );
                let client = match connecting.outcome().await {
                    Ok(Ok(Ok(client))) => client,
                    Ok(Ok(Err(error))) => return Err(CastError::Connect(error.to_string())),
                    Ok(Err(bug)) | Err(Unfinished::Panicked(bug)) => {
                        return Err(CastError::Internal(TaskFailed::Panicked(bug)));
                    }
                    Err(stopped) => return Err(CastError::Connect(stopped.to_string())),
                };
                let channel =
                    CastChannel::new(client, self.runtime.clone(), self.diagnostics.clone());
                (RendererLink::Pushed(Box::new(channel)), RendererFlavor::Cast)
            }
            RendererConnection::Dlna { av_transport_url, rendering_control_url, .. } => {
                let channel =
                    DlnaChannel::connect(av_transport_url.clone(), rendering_control_url.clone())
                        .map_err(|e| CastError::Connect(e.to_string()))?;
                (RendererLink::Polled(Box::new(channel)), RendererFlavor::Dlna)
            }
            // AirPlay is handled in `cast_to` before it reaches here — it has no
            // fetch-a-URL channel.
            RendererConnection::AirPlay { .. } => {
                return Err(CastError::Connect(
                    "AirPlay does not use a control channel".to_string(),
                ));
            }
        };

        let media_source = self.ensure_server(flavor).await?;

        self.hand_over(number, || {
            self.playback.play_on(link, device.receiver(), media_source);
        })
    }

    /// Where a receiver of `flavor` fetches from the session server, which
    /// starts here unless one is serving. The source is read under the lock
    /// that finds or installs the server: the end of an earlier cast takes
    /// the server on another task.
    async fn ensure_server(
        &self,
        flavor: RendererFlavor,
    ) -> Result<RendererMediaSource, CastError> {
        let panicked = {
            let mut slot = self.server.lock().unwrap();
            match slot.as_ref() {
                Some(server) if !server.panicked() => return Ok(server.media_source(flavor)),
                Some(_) => slot.take(),
                None => None,
            }
        };
        if let Some(panicked) = panicked {
            panicked.stop().await;
        }
        // A server that panics serves nothing more: end the cast it served,
        // and the next cast starts another in its place.
        let playback = self.playback.clone();
        let server = SessionServer::start(
            self.records.clone(),
            self.files.clone(),
            self.track_streams.clone(),
            self.serving,
            &self.diagnostics,
            move || playback.stop_remote(),
        )
        .await
        .map_err(CastError::Serving)?;
        // `close` closes the controller before it takes the server, so one
        // installed here is one it stops.
        let installed = {
            let mut slot = self.server.lock().unwrap();
            if self.closed() {
                Err(server)
            } else {
                Ok(slot.insert(server).media_source(flavor))
            }
        };
        match installed {
            Ok(media_source) => Ok(media_source),
            Err(refused) => {
                refused.stop().await;
                Err(CastError::CalledOff)
            }
        }
    }

    /// Whether [`Self::close`] has begun: it takes the tasks first.
    fn closed(&self) -> bool {
        lock_or_crash(&self.diagnostics, "the casting tasks", &self.tasks).is_none()
    }

    /// Call off a cast still connecting and each one asked for from now on,
    /// and end each wait on an AirPlay receiver, refusing later connections:
    /// a pairing or a session's setup under way fails, and a running session
    /// sends its TEARDOWN without waiting for the reply. A library's close
    /// calls this before playback shuts down, since playback's thread waits
    /// on the receiver itself. A pairing whose code was sent runs to its end.
    pub fn end_receiver_waits(&self) {
        // The casts are called off before the waits end, so a cast whose
        // connection fails for an ended wait finds itself called off.
        self.asked.send_replace(None);
        self.receiver_stop.end();
    }

    /// Close casting, once playback has shut down: call off a cast still
    /// connecting and end each wait on a receiver, end the background tasks
    /// and the browse, and stop the session server. When this returns casting
    /// reads and writes nothing of the library, and no later cast or browse
    /// starts.
    pub async fn close(&self) {
        let tasks = lock_or_crash(&self.diagnostics, "the casting tasks", &self.tasks).take();
        let tasks = tasks.unwrap_or_default();
        self.end_receiver_waits();
        for task in &tasks {
            task.abort();
        }
        for task in tasks {
            task.ended().await;
        }
        self.with_discovery(|discovery| discovery.stop());
        let server = self.server.lock().unwrap().take();
        if let Some(server) = server {
            server.stop().await;
        }
    }
}

#[async_trait::async_trait]
impl CastOutput for CastController {
    /// `asker` opened: browse for it. Idempotent, and a place that opens while
    /// a browse runs joins it. The setting is read off the caller's thread;
    /// browsing starts once it is, unless every place closed meanwhile.
    fn start_discovery(self: Arc<Self>, asker: BrowsingFor) {
        self.browsing_asked().insert(asker);
        let controller = self.clone();
        self.start_task(async move {
            controller.decide_browsing().await;
            #[cfg(test)]
            controller.browsing_decided.send_modify(|decided| *decided += 1);
        });
    }

    /// `asker` closed: the browse ends with the last place open.
    fn stop_discovery(&self, asker: BrowsingFor) {
        self.browsing_asked().remove(&asker);
        self.with_discovery(|discovery| {
            if self.browsing_asked().is_empty() {
                discovery.stop();
            }
        });
    }

    /// Stop casting: call off a cast still connecting, and tell the playback
    /// service, which ends the session and announces the return to local; the
    /// status follower then stops the server. Under the lock a cast moves
    /// playback under, so no cast asked for before the stop lands after it.
    fn stop_casting(&self) {
        self.asked.send_modify(|last| {
            if let Some(last) = last {
                *last += 1;
            }
            self.playback.stop_remote();
        });
    }

    async fn cast_to(
        &self,
        device_id: &str,
        prompt: Arc<dyn CodePrompt>,
    ) -> Result<(), CastStartError> {
        CastController::cast_to(self, device_id, prompt).await.map_err(|error| match error {
            CastError::CalledOff => CastStartError::CalledOff,
            error => CastStartError::Failed(CategorizedError::new(error.category(), error)),
        })
    }
}

#[cfg(all(test, feature = "discovery-test"))]
coven::read!(
    DiscoveredReceiverValues,
    r#"
    SELECT receiver.*
    FROM @bae_playback::renderer::picker::DiscoveredReceivers AS receiver
    ORDER BY receiver.id
"#
);

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
