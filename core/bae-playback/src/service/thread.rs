//! The playback thread: one [`PlaybackService`] after another.
//!
//! The thread outlives the services it runs. One that ends on a panic is told
//! once to whoever follows playback, and no other starts until the handle
//! sends a command: a bug that ends every service is met once per press, never
//! in a loop.
//!
//! The handle's commands wait in the thread's one channel, so a command sent
//! while a service dies or the next one starts stays in order and reaches the
//! next one. What a service's own parts send it carries that service's number
//! ([`OwnCommands`]): a part that outlived its service, or the report of its
//! end, reaches no other. The command that starts a service comes off the
//! channel, so each start spends a command: when that service ends before
//! serving it, the command ends with it, its waiting caller fails, and the
//! end's report tells the person.
//!
//! A fresh service holds only what outlives one: the tables and the rows.

use super::*;

use crate::progress::{progress_channel, ProgressSender};
use bae_store::live_results::{Undelivered, UndeliveredChanges};

use bae_util::task_failure::{caught, caught_sync, Bug};
use bae_util::worker_thread::WorkerThread;
use std::ops::ControlFlow;

/// Names the thread, and the bug a panic that ends a service is reported as.
const PLAYBACK_THREAD: &str = "playback service thread";

/// What the playback thread's channel carries.
#[derive(Debug)]
pub(crate) enum PlaybackMessage {
    /// From the handle, for whichever service serves it.
    Asked { command: PlaybackCommand, undelivered: Undelivered },
    /// From a service's own parts, for that service alone.
    Own { service: u64, command: PlaybackCommand, undelivered: Undelivered },
}

impl PlaybackMessage {
    /// `command` as the handle sends it, counted in `changes` as a change on
    /// its way until a service has served it.
    pub(crate) fn asked(command: PlaybackCommand, changes: &UndeliveredChanges) -> Self {
        Self::Asked { command, undelivered: changes.start() }
    }
}

/// The device a service opens its outputs from, which tells the given report
/// when a stream's device reports the stream can't go on.
pub(super) type ServiceAudioDevice =
    Box<dyn Fn(crate::audio_output::InvalidationReport) -> Arc<dyn AudioOutputDevice> + Send>;

/// How one service's parts send it commands.
#[derive(Clone)]
pub(crate) struct OwnCommands {
    service: u64,
    channel: tokio_mpsc::UnboundedSender<PlaybackMessage>,
    changes: UndeliveredChanges,
}

impl OwnCommands {
    /// The first service's, over the thread's `channel`.
    fn first(
        channel: tokio_mpsc::UnboundedSender<PlaybackMessage>,
        changes: UndeliveredChanges,
    ) -> Self {
        Self { service: 0, channel, changes }
    }

    /// A first service's commands, over a channel of their own.
    #[cfg(test)]
    pub(crate) fn channel() -> (Self, tokio_mpsc::UnboundedReceiver<PlaybackMessage>) {
        let (channel, messages) = tokio_mpsc::unbounded_channel();
        (Self::first(channel, UndeliveredChanges::new(coven::task::HeardBugs::shared())), messages)
    }

    fn of_the_next_service(&self) -> Self {
        Self {
            service: self.service + 1,
            channel: self.channel.clone(),
            changes: self.changes.clone(),
        }
    }
}

/// Send a service a command of its own, warning if the thread has shut down.
pub(crate) fn dispatch_command(commands: &OwnCommands, command: PlaybackCommand) {
    let undelivered = commands.changes.start();
    let message = PlaybackMessage::Own { service: commands.service, command, undelivered };
    if let Err(unsent) = commands.channel.send(message) {
        warn!("playback command channel closed; dropped {:?}", unsent.0);
    }
}

/// The next command for the service numbered `service`, leaving behind what
/// an ended service's parts sent.
async fn next_command(
    messages: &mut tokio_mpsc::UnboundedReceiver<PlaybackMessage>,
    service: u64,
) -> Option<(PlaybackCommand, Undelivered)> {
    loop {
        match messages.recv().await? {
            PlaybackMessage::Asked { command, undelivered } => return Some((command, undelivered)),
            PlaybackMessage::Own { service: sender, command, undelivered } if sender == service => {
                return Some((command, undelivered))
            }
            PlaybackMessage::Own { command, .. } => {
                debug!("dropped {command:?}: the service it was for has ended");
            }
        }
    }
}

/// With no service running, wait for the command that starts one: any the
/// handle sends but a state save, which has nothing to save, and a shutdown,
/// which ends the wait with none.
fn next_starter(
    messages: &mut tokio_mpsc::UnboundedReceiver<PlaybackMessage>,
) -> Option<(PlaybackCommand, Undelivered)> {
    loop {
        let message =
            messages.blocking_recv().expect("the thread holds a sender of its own channel");
        match message {
            PlaybackMessage::Own { command, .. } => {
                debug!("dropped {command:?}: the service it was for has ended");
            }
            PlaybackMessage::Asked { command: PlaybackCommand::Shutdown(reply), .. } => {
                if reply.send(()).is_err() {
                    debug!("shutdown asked for by a caller that stopped waiting");
                }
                return None;
            }
            PlaybackMessage::Asked { command: PlaybackCommand::SaveState(reply), .. } => {
                if reply.send(Ok(())).is_err() {
                    debug!("state save asked for by a caller that stopped waiting");
                }
            }
            PlaybackMessage::Asked { command, undelivered } => return Some((command, undelivered)),
        }
    }
}

/// How a service starts.
enum ServiceStart {
    /// As the library opens: it resumes what the library holds when
    /// "restore on launch" says so.
    Launch { restore_playback: bool },
    /// After another service ended, taking up what that one left, to serve
    /// `starter` first. A service that ends before serving it takes it along.
    AfterAnEnd { starter: (PlaybackCommand, Undelivered) },
}

/// What the thread starts each service from, and what outlives them.
struct PlaybackThread {
    store: bae_store::Store,
    records: bae_records::Records,
    profiles: bae_members::Profiles,
    ids: coven::IdSourceRef,
    /// The installation's budget of open files, which each service's preview
    /// and file buffers take their places from.
    files: coven::FileBudget,
    queue_tables: crate::tables::PlaybackQueueTables,
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    progress_tx: ProgressSender,
    progress_handle: PlaybackProgressHandle,
    position_update_interval_ms: u32,
    clock: crate::PlaybackClockRef,
    audio_focus: crate::AudioFocus,
    audio_device: ServiceAudioDevice,
    arbiter: Arc<FetchArbiter>,
    playing_bytes: tokio::sync::watch::Sender<Option<PlayingBytes>>,
    /// The time zone the app last told playback, which each service takes its
    /// plays' days in.
    local_zone: tokio::sync::watch::Receiver<Option<crate::LocalZoneRef>>,
    /// The device's loudness setting, which the handle sets and each
    /// service's tracks play by.
    replay_gain_mode: crate::ReplayGainModeCell,
}

impl PlaybackThread {
    /// Run services over the thread's channel until a shutdown has been
    /// served, the first as the library opens.
    fn run(
        self,
        channel: tokio_mpsc::UnboundedSender<PlaybackMessage>,
        messages: &mut tokio_mpsc::UnboundedReceiver<PlaybackMessage>,
        restore_playback: bool,
    ) {
        let mut commands = OwnCommands::first(channel, self.store.undelivered_changes());
        let mut start = ServiceStart::Launch { restore_playback };
        loop {
            // Each event it follows catches its own panic; a panic outside
            // them ends the follower, and the join below goes on.
            let follower = self.diagnostics.spawn_reported(
                &self.runtime_handle,
                "follow the playback service",
                follow_the_service(
                    self.progress_handle.subscribe_all(),
                    commands.clone(),
                    self.diagnostics.clone(),
                ),
                |_| {},
            );
            let Err(bug) = caught_sync(PLAYBACK_THREAD, || self.serve(start, &commands, messages))
            else {
                return;
            };
            let reason = crate::PlaybackErrorReason::internal(self.diagnostics.panicked(bug));
            self.diagnostics
                .event(TelemetryEvent::PlaybackFailed { operation: PlaybackOperation::Panic });
            self.report_the_end(reason);
            // Its follower ends on hearing that end, which the fan-out
            // forwards after it kept the levels told before it: the next
            // service reads the level this one set, and its own follower hears
            // nothing of this one.
            if let Err(error) = self.runtime_handle.block_on(follower.outcome()) {
                warn!("the ended service's follower ended without hearing its end: {error}");
            }
            let Some(starter) = next_starter(messages) else {
                return;
            };
            commands = commands.of_the_next_service();
            start = ServiceStart::AfterAnEnd { starter };
        }
    }

    /// Run one service until a shutdown has been served.
    fn serve(
        &self,
        start: ServiceStart,
        commands: &OwnCommands,
        messages: &mut tokio_mpsc::UnboundedReceiver<PlaybackMessage>,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create runtime");
        rt.block_on(async {
            let audio_device = (self.audio_device)({
                let commands = commands.clone();
                crate::audio_output::InvalidationReport::new(move || {
                    dispatch_command(&commands, PlaybackCommand::OutputInvalidated)
                })
            });
            let output = audio_device.open_output();
            // At full volume until playback restores the level the person set.
            let audio_output =
                PlayerOutput::new(output, AudioOutputControls::new(crate::Volume::FULL));
            let mut service =
                self.service(rt.handle().clone(), commands, audio_device, audio_output);
            let (taken_up, starter) = match start {
                ServiceStart::Launch { restore_playback: true } => {
                    (caught("restore playback", service.restore_saved_playback()).await, None)
                }
                // "Restore on launch" off starts with nothing in playback;
                // opening the library emptied the queue for it.
                ServiceStart::Launch { restore_playback: false } => {
                    debug!("restore on launch is off; starting with nothing in playback");
                    (Ok(()), None)
                }
                ServiceStart::AfterAnEnd { starter } => {
                    let taken_up = service.restore_saved_playback();
                    (caught("take up what the ended service left", taken_up).await, Some(starter))
                }
            };
            if let Err(failed) = taken_up {
                service.recover_from_panic(failed).await;
            }
            service.run(starter, messages).await;
        })
    }

    /// A service with nothing playing, over this thread's parts.
    fn service(
        &self,
        runtime: tokio::runtime::Handle,
        commands: &OwnCommands,
        audio_device: Arc<dyn AudioOutputDevice>,
        audio_output: PlayerOutput,
    ) -> PlaybackService {
        PlaybackService {
            runtime: runtime.clone(),
            store: self.store.clone(),
            records: self.records.clone(),
            profiles: self.profiles.clone(),
            ids: self.ids.clone(),
            diagnostics: self.diagnostics.clone(),
            command_tx: commands.clone(),
            progress_tx: self.progress_tx.clone(),
            playback_queue: PlaybackQueue::new(self.queue_tables.clone()),
            audio_focus: self.audio_focus.clone(),
            audio_device,
            audio_output,
            output: None,
            slot: PlaybackSlot::Stopped,
            listening: None,
            buffered_listening: Vec::new(),
            audible_completion: None,
            load_generation_counter: 0,
            remote_sessions_started: 0,
            preloaded_next: None,
            volume: OutputVolume::new(),
            preview: PreviewPlayer::new(
                runtime.clone(),
                self.progress_tx.clone(),
                commands.clone(),
                self.position_update_interval_ms,
                self.diagnostics.clone(),
                self.files.clone(),
            ),
            position_update_interval_ms: self.position_update_interval_ms,
            file_buffers: FileBuffers::new(
                self.arbiter.clone(),
                self.playing_bytes.clone(),
                self.files.clone(),
            ),
            silence: None,
            persisted_position: None,
            level_unread: false,
            repeat_unread: false,
            resume_unread: false,
            first_audio_pending: None,
            renderer: Renderer::Local,
            clock: self.clock.clone(),
            local_zone: self.local_zone.clone(),
            replay_gain_mode: self.replay_gain_mode.clone(),
            load_under_way: None,
            staged_sides: advance::track_infos_follow(
                &self.store,
                "read the staged crossing's sides for playback",
                &self.diagnostics,
            ),
            held_tracks: advance::track_infos_follow(
                &self.store,
                "read the tracks playback holds",
                &self.diagnostics,
            ),
        }
    }

    /// The running service ended for `reason`: tell whoever follows playback,
    /// the one time it is told, and let go of what the service held outside
    /// itself. Playback is stopped, here, previewing nothing.
    fn report_the_end(&self, reason: crate::PlaybackErrorReason) {
        self.playing_bytes.send_replace(None);
        self.audio_focus.release();
        for event in [
            PlaybackProgress::PlaybackError { reason },
            PlaybackProgress::StateChanged { state: PlaybackState::Stopped },
            PlaybackProgress::RemoteStatusChanged { remote: crate::RemotePlayback::Local },
            PlaybackProgress::PreviewStateChanged(crate::PreviewState::Idle),
            PlaybackProgress::ServiceEnded,
        ] {
            emit_progress(&self.progress_tx, event);
        }
    }
}

/// Turn what the service reports into the commands it asks of itself, until
/// its end is heard.
async fn follow_the_service(
    mut feed: crate::PlaybackProgressFeed,
    commands: OwnCommands,
    diagnostics: Diagnostics,
) {
    while let Some(progress) = feed.recv().await {
        if matches!(progress, PlaybackProgress::ServiceEnded) {
            return;
        }
        // One event at a time: a panic turning one into a command is
        // reported, and the next is served.
        let followed =
            caught_sync("follow a playback event", || follow_progress(&commands, progress));
        if let Err(bug) = followed {
            diagnostics.panicked(bug);
        }
    }
}

/// Turn a progress event into the command it asks of the service loop: a
/// completed track advances the queue, and a mid-flight failure halts playback.
pub(super) fn follow_progress(commands: &OwnCommands, progress: PlaybackProgress) {
    match progress {
        PlaybackProgress::TrackCompleted { track_id } => {
            info!("Auto-advance: Track completed, sending AutoAdvance command: {track_id}");
            dispatch_command(commands, PlaybackCommand::AutoAdvance { track_id });
        }
        // A mid-flight read failure fails the buffer and the decoder exits
        // without a TrackCompleted, so without this the UI would sit in
        // Playing forever.
        PlaybackProgress::PlaybackError { .. } => {
            dispatch_command(commands, PlaybackCommand::HaltOnError);
        }
        // A preview's failure ends the preview, which reported it; it never
        // halts the main player.
        PlaybackProgress::PreviewFailed { .. } => {}
        // The track stays paused, for the next press.
        PlaybackProgress::StaysPaused { .. } => {}
        _ => {}
    }
}

impl PlaybackService {
    pub(super) fn start_inner(
        store: bae_store::Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        ids: coven::IdSourceRef,
        files: coven::FileBudget,
        queue_tables: crate::tables::PlaybackQueueTables,
        now_row: crate::tables::PlaybackNowRow,
        timeline_row: crate::tables::PlaybackTimelineRow,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        position_update_interval_ms: u32,
        restore_playback: bool,
        audio_device: ServiceAudioDevice,
        clock: crate::PlaybackClockRef,
        audio_focus: crate::AudioFocus,
        replay_gain_mode: bae_preferences::ReplayGainMode,
        fetch_window: u64,
    ) -> PlaybackHandle {
        let replay_gain_mode = crate::ReplayGainModeCell::new(replay_gain_mode);
        let (progress_tx, progress_rx) = progress_channel(store.undelivered_changes());
        let arbiter = FetchArbiter::with_window(fetch_window);
        let (playing_bytes, playing_bytes_rx) = tokio::sync::watch::channel(None);
        let (local_zone_tx, local_zone) =
            tokio::sync::watch::channel::<Option<crate::LocalZoneRef>>(None);
        let progress_handle = PlaybackProgressHandle::new(
            progress_rx,
            runtime_handle.clone(),
            clock.clone(),
            now_row,
            timeline_row,
            diagnostics.clone(),
        );
        let bugs = diagnostics.bug_sink();
        let changes = store.undelivered_changes();
        let thread = PlaybackThread {
            store,
            records,
            profiles,
            ids,
            files,
            queue_tables,
            diagnostics,
            runtime_handle,
            progress_tx,
            progress_handle: progress_handle.clone(),
            position_update_interval_ms,
            clock,
            audio_focus,
            audio_device,
            arbiter: arbiter.clone(),
            playing_bytes,
            local_zone,
            replay_gain_mode: replay_gain_mode.clone(),
        };
        #[expect(
            clippy::disallowed_methods,
            reason = "the playback service is a composition root: it owns this thread and stops it"
        )]
        let worker = WorkerThread::spawn(PLAYBACK_THREAD, bugs, move |channel, messages| {
            thread.run(channel, messages, restore_playback)
        });
        PlaybackHandle::new(
            worker,
            progress_handle,
            playing_bytes_rx,
            Arc::new(local_zone_tx),
            replay_gain_mode,
            changes,
        )
    }

    /// Serve `starter`, then `commands`, and what else wakes the loop, until
    /// a shutdown has been served.
    pub(super) async fn run(
        &mut self,
        mut starter: Option<(PlaybackCommand, Undelivered)>,
        commands: &mut tokio_mpsc::UnboundedReceiver<PlaybackMessage>,
    ) {
        info!("PlaybackService started");
        let service = self.command_tx.service;
        let mut countdown = deadline_wait::DeadlineWait::new();
        let mut audible = deadline_wait::DeadlineWait::new();
        let mut silence = deadline_wait::DeadlineWait::new();
        // The count of the command served last, until the next turn has
        // counted the load it left under way.
        let mut served = None;
        loop {
            let follows = caught_sync(
                "follow the storage wait, the deadlines, the staged sides, the held tracks and a load",
                || {
                    self.follow_storage_wait();
                    countdown.follow(self.side_pause_countdown_deadline(), self.clock.as_ref());
                    audible.follow(self.audible_deadline(), self.clock.as_ref());
                    silence.follow(self.silence_deadline(), self.clock.as_ref());
                    self.file_buffers.set_listened(self.is_listened_to());
                    self.follow_staged_sides();
                    self.follow_held_tracks();
                    self.follow_load();
                },
            );
            if let Err(failed) = follows {
                self.recover_from_panic(failed).await;
                continue;
            }
            drop(served.take());
            let wake = if let Some((command, undelivered)) = starter.take() {
                served = Some(undelivered);
                Wake::Command(command)
            } else {
                tokio::select! {
                    (_, sides) = self.staged_sides.next() => Wake::StagedSides(sides),
                    () = audio_events_ready(&self.output) => Wake::AudioEvents,
                    deadline = countdown.elapsed(), if countdown.is_armed() => Wake::CountdownElapsed(deadline),
                    _ = audible.elapsed(), if audible.is_armed() => Wake::AudibleDeadline,
                    deadline = silence.elapsed(), if silence.is_armed() => Wake::SilenceLasted(deadline),
                    Some((command, undelivered)) = next_command(commands, service) => {
                        served = Some(undelivered);
                        Wake::Command(command)
                    }
                    (held, infos) = self.held_tracks.next() => Wake::HeldTracks { held, infos },
                    () = self.file_buffers.storage_wait_changed() => Wake::StorageWait,
                    else => break,
                }
            };
            // One wake at a time under one boundary: a panic in it is reported
            // and stops playback with an error, and the loop serves the next.
            match caught("serve playback", self.serve(wake)).await {
                Ok(ControlFlow::Continue(())) => {}
                Ok(ControlFlow::Break(())) => break,
                Err(failed) => self.recover_from_panic(failed).await,
            }
        }
        info!("PlaybackService stopped");
    }

    /// Act on what woke the loop. `Break` once a shutdown has been served.
    async fn serve(&mut self, wake: Wake) -> ControlFlow<()> {
        match wake {
            Wake::StagedSides(sides) => self.handle_staged_crossing_sides(sides).await,
            Wake::AudioEvents => {
                self.drain_current_audio_events().await;
                self.checkpoint_listening().await;
            }
            Wake::AudibleDeadline => {
                self.observe_remote_now();
                self.checkpoint_listening().await;
                self.publish_audible_completion();
            }
            Wake::CountdownElapsed(deadline) => self.side_pause_countdown_elapsed(deadline).await,
            Wake::Command(command) => return self.handle_command(command).await,
            Wake::HeldTracks { held, infos } => self.handle_held_tracks(held, infos).await,
            Wake::StorageWait => self.show_storage_wait(),
            Wake::SilenceLasted(deadline) => self.silence_lasted(deadline).await,
        }
        ControlFlow::Continue(())
    }

    /// A panic stopped what the loop was serving: report it, and stop
    /// playback with an error. The pipeline it left can't be trusted, so its
    /// output goes first, before the stop reads anything from it.
    pub(super) async fn recover_from_panic(&mut self, bug: Bug) {
        let failed = self.diagnostics.panicked(bug);
        self.fail_playback(PlaybackOperation::Panic, crate::PlaybackErrorReason::internal(&failed));
        self.discard_output();
        if let Err(again) = caught("stop playback after a panic", self.stop()).await {
            self.diagnostics.panicked(again);
        }
    }
}

/// Complete once the output's stream, while it has one open, pushed audio
/// events.
async fn audio_events_ready(output: &Option<OutputStream>) {
    match output.as_ref().and_then(|out| out.open.as_ref()) {
        Some(open) => open.audio_events.ready().await,
        None => std::future::pending().await,
    }
}

/// What woke the service loop.
enum Wake {
    StagedSides(Vec<PlaybackTrackInfo>),
    /// The output pushed audio events: drain them.
    AudioEvents,
    CountdownElapsed(time::UtcDateTime),
    /// Audio still in the AirPlay receiver has been heard, or a play in it
    /// came to count as played (`audible_deadline`).
    AudibleDeadline,
    Command(PlaybackCommand),
    /// The library's facts of the tracks playback holds, `held`, which
    /// leave out each one it no longer holds.
    HeldTracks {
        held: Vec<String>,
        infos: Vec<PlaybackTrackInfo>,
    },
    /// What the current track waits on storage for changed.
    StorageWait,
    /// The current track has had no audio for as long as playback waits for
    /// it (`silence_deadline`).
    SilenceLasted(time::UtcDateTime),
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
