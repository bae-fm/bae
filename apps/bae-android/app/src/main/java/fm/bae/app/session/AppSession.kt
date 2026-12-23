package fm.bae.app.session

import android.content.Context
import android.content.Intent
import androidx.glance.appwidget.updateAll
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.data.BrowserPageStores
import fm.bae.app.data.Cast
import fm.bae.app.data.CastStart
import fm.bae.app.data.CastStore
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.ImageStore
import fm.bae.app.data.Library
import fm.bae.app.data.LibraryQueryStores
import fm.bae.app.data.OpenLibraryStores
import fm.bae.app.data.PersonStore
import fm.bae.app.data.PictureTileStore
import fm.bae.app.data.SessionMessages
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.data.castEndedFailure
import fm.bae.app.failure
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.DeviceTimeZone
import fm.bae.fastvalues.LatestFeed
import fm.bae.fastvalues.feed
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.UnansweredReads
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.bae_bridge.BridgeDiagnosticsInterface
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeCancellation

private val logger = BaeLogger("bae.OpenLibrary")

/** How many tracks the Media3 playlist lists after the current one: the Up Next tracks, then the context's tracks, in
 *  the order core sends them for the session. */
internal const val SESSION_UP_NEXT_LIMIT = 100

/**
 * One open library: the open [OpenLibraryHandle] plus the stores and services wired
 * around it. Built by [AppSessionHolder] once the handle is open and its store
 * keys are held. Mirrors the macOS `AppService`.
 */
class OpenLibrary(
    val libraryId: String,
    val appHandle: OpenLibraryHandle,
    val diagnostics: BridgeDiagnosticsInterface,
    private val stores: OpenLibraryStores,
    private val runtime: OpenLibraryRuntime,
    private val appContext: Context,
) {
    // Library is always a thin wrapper around appHandle; construct it here rather
    // than requiring callers to pass a separately-constructed instance.
    val library = Library(appHandle)
    val newCancellation: () -> BridgeCancellation get() = runtime.newCancellation
    val browserPages = BrowserPageStores(library, appContext, runtime.errors, runtime.scope)
    val libraryQueries = LibraryQueryStores(library, runtime.scope)

    /** This device's person, whose picture ends the library's top bar. */
    val person = PersonStore(appHandle.settingsArea, runtime.scope, runtime.bugs)
    val playback: BaeCorePlayer get() = runtime.playback

    // Every image the app shows resolves through this store, and its cache entries
    // are keyed on this library's image ids — so it lives and dies with the
    // session, not the process.
    val imageStore =
        ImageStore(appHandle, runtime.scope.coroutineContext[UnansweredReads], runtime.imageDispatchers.images)

    // The tiles the gallery zooms pictures from, read from this library.
    val pictureTiles =
        PictureTileStore(appHandle, runtime.imageDispatchers.tiles, runtime.scope.coroutineContext[UnansweredReads])

    // Holds the multicast lock discovery needs, so it is built with the session
    // rather than per picker.
    val cast = Cast(appHandle.playbackArea, appContext)

    // The cast connecting belongs to the open library, not to the picker or the page that started it.
    val castStart =
        CastStart(
            scope = runtime.scope,
            castTo = cast::castTo,
            failureOf = { e ->
                runtime.errors.display(e)?.let { CastStart.Failure(it) }
            },
            pickerOpen = { cast.pickerOpen },
            tell = { messages.show(it) },
        )
    val configStore: ConfigStore get() = stores.config
    val syncStatusStore: SyncStatusStore get() = stores.syncStatus
    val syncActivityStore: SyncActivityStore get() = stores.syncActivity
    val downloadStore: DownloadStore get() = stores.downloads
    val castStore: CastStore get() = stores.cast

    /** The snackbar messages of this library's screens: failed actions with Retry, and failures with no screen. */
    val messages: SessionMessages get() = runtime.messages

    /** Where this library's code reports a broken guarantee without crashing. */
    val bugs: BugReports get() = runtime.bugs

    /** How this library's screens word a failure they show: the one instance the session itself words its own with. */
    val errors: ErrorDisplays get() = runtime.errors
    private var widgetJob: Job? = null
    private var memoryRelease: MemoryRelease? = null
    private var sortLanguage: SortLanguage? = null

    /**
     * How many of this library's screens are composed. Closing waits for none
     * to be, so a tap on a screen that is going away can never reach a closed
     * handle: the holder takes the screens down first, then closes.
     */
    private val shownScreens = MutableStateFlow(0)
    private val screenSubscriptions = mutableListOf<ScreenSubscription<*>>()
    private val _playbackFailure = MutableStateFlow<BridgePlaybackErrorReason?>(null)

    /**
     * Why playback last failed, which the app's snackbar shows wherever the person is; null once playback plays
     * again or the person dismisses the snackbar ([dismissPlaybackFailure]).
     */
    val playbackFailure: StateFlow<BridgePlaybackErrorReason?> = _playbackFailure.asStateFlow()

    /** The fast streams' feeds, which stop with [screenSubscriptions]. */
    private val streamFeeds = mutableListOf<LatestFeed>()

    /**
     * Subscribe to retained values first, then route transient notifications
     * through the event adapter, and give back its store's cached memory each
     * time Android asks ([MemoryRelease]).
     *
     * The [PlaybackService] is not started here: Android starts a service only
     * from the foreground, so `PlaybackSystemHooks` starts it when playback
     * begins on screen.
     */
    fun screenShown() {
        shownScreens.update { it + 1 }
    }

    fun screenGone() {
        shownScreens.update { it - 1 }
    }

    fun wireUp(
        scope: CoroutineScope,
        started: SessionStartSubscriptions,
    ) {
        subscribeToValues(scope, started)
        appHandle.playbackArea.setLocalTimeZone(DeviceTimeZone())
        person.start()
        memoryRelease = MemoryRelease(appContext, scope, appHandle::releaseMemory).also(MemoryRelease::start)
        sortLanguage =
            SortLanguage(appContext, scope, appHandle.settingsArea::setSortLanguage).also(SortLanguage::start)
        observeNowPlayingForWidget(scope)
    }

    private fun subscribeToValues(
        scope: CoroutineScope,
        started: SessionStartSubscriptions,
    ) {
        screenSubscriptions +=
            ScreenSubscription.ofChanges(
                started.config.rest,
                scope,
                onValue = stores.config::setConfig,
                onError = { error -> messages.show(subscriptionFailed("settings", error)) },
            )
        screenSubscriptions +=
            ScreenSubscription.ofChanges(
                started.recordedStorage.rest,
                scope,
                onValue = stores.config::setRecordedStorage,
                onError = { error -> messages.show(subscriptionFailed("storage", error)) },
            )
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.syncArea.subscribeSyncStatus().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { value -> stores.syncStatus.apply(value, runtime.errors) },
                onError = { error -> subscriptionFailed("sync status", error)?.let { stores.syncStatus.fail() } },
            )
        subscribeToSyncActivity(scope)
        streamFeeds +=
            stores.syncActivity.bars.feed(appHandle, scope) { bugs.report("read the Activity transfer bars", it) }
        screenSubscriptions += playbackValues(scope)
        screenSubscriptions += playbackTimeline(scope)
        streamFeeds +=
            playback.trackBuffered.feed(appHandle.playbackArea, scope) {
                bugs.report("read the playing track's held bytes", it)
            }
        subscribeToTransfers(scope, started)
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.playbackArea.subscribeCastReceivers().let { pulled(it::next, it::cancel) },
                scope,
                onValue = stores.cast::setReceivers,
                // The picker keeps the list it has; the next read that succeeds replaces it.
                onError = { error -> subscriptionFailed("cast receivers", error) },
            )
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.playbackArea.subscribeCastPickerListsNothing().let { pulled(it::next, it::cancel) },
                scope,
                onValue = stores.cast::setListsNothing,
                onError = { error -> subscriptionFailed("whether the cast picker lists nothing", error) },
            )
        screenSubscriptions += queueStatus(scope)
        screenSubscriptions += upNext(scope)
        screenSubscriptions += sessionUpNext(scope)
    }

    /** What sync is doing: each of the indicator and the Activity lines is a read of its own. */
    private fun subscribeToSyncActivity(scope: CoroutineScope) {
        val activity = stores.syncActivity
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.syncArea.subscribeSyncIndicator().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyIndicator,
                onError = { error -> failedActivityRead("sync indicator", SyncActivityStore.Read.INDICATOR, error) },
            )
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.syncArea.subscribeSyncing().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { activity.applySyncing(it.syncing) },
                onError = { error -> failedActivityRead("syncing", SyncActivityStore.Read.SYNCING, error) },
            )
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.syncArea.subscribeUploadingLine().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyUploads,
                onError = { error -> failedActivityRead("Uploading line", SyncActivityStore.Read.UPLOADS, error) },
            )
        screenSubscriptions +=
            ScreenSubscription(
                appHandle.syncArea.subscribePinningLine().let { pulled(it::next, it::cancel) },
                scope,
                onValue = activity::applyPins,
                onError = { error -> failedActivityRead("Pinning line", SyncActivityStore.Read.PINS, error) },
            )
    }

    /** The downloads and uploads: the download counts, whether files wait for Wi-Fi, and their fast transfers. */
    private fun subscribeToTransfers(
        scope: CoroutineScope,
        started: SessionStartSubscriptions,
    ) {
        screenSubscriptions +=
            ScreenSubscription.ofChanges(
                started.downloadCounts.rest,
                scope,
                onValue = stores.downloads::setCounts,
                onError = { error -> subscriptionFailed("downloads", error)?.let(stores.downloads::fail) },
            )
        streamFeeds +=
            stores.downloads.releaseProgress
                .feed(appHandle, scope) { bugs.report("read the download transfers", it) }
        screenSubscriptions +=
            ScreenSubscription.ofChanges(
                started.unmeteredOnly.rest,
                scope,
                onValue = stores.downloads::setUnmeteredOnly,
                onError = { error ->
                    subscriptionFailed("Wi-Fi only", error)?.let(stores.downloads::failUnmeteredOnly)
                },
            )
    }

    /** The queue's status as the player and its screens show it: its context, shuffle, repeat and transport flags. */
    private fun queueStatus(scope: CoroutineScope) =
        ScreenSubscription(
            appHandle.playbackArea.subscribeQueueStatus().let { pulled(it::next, it::cancel) },
            scope,
            onValue = playback::onQueueStatus,
            onError = { error ->
                subscriptionFailed("queue status", error)?.let(playback.readFailures::failQueueStatus)
            },
        )

    /** Up Next as the player and its screens show it. */
    private fun upNext(scope: CoroutineScope) =
        ScreenSubscription(
            appHandle.playbackArea.subscribeUpNext().let { pulled(it::next, it::cancel) },
            scope,
            onValue = playback::onUpNext,
            onError = { error -> subscriptionFailed("up next", error)?.let(playback.readFailures::failUpNext) },
        )

    /** The tracks the system media session lists after the current one, which one query returns. */
    private fun sessionUpNext(scope: CoroutineScope) =
        ScreenSubscription(
            appHandle.playbackArea
                .subscribeSessionUpNext(SESSION_UP_NEXT_LIMIT.toUInt())
                .let { pulled(it::next, it::cancel) },
            scope,
            onValue = playback::onSessionUpNext,
            onError = { error ->
                subscriptionFailed("session up next", error)?.let(playback.readFailures::failSessionUpNext)
            },
        )

    /** What playback is doing, which also says when playback failed. */
    private fun playbackValues(scope: CoroutineScope) =
        ScreenSubscription(
            appHandle.playbackArea.subscribePlaybackValues().let { pulled(it::next, it::cancel) },
            scope,
            onValue = { value ->
                playback.applyValues(value)
                stores.cast.applyStatus(value.remote)?.let(::announceCastEnded)
                _playbackFailure.value = value.failure
            },
            onError = { error ->
                subscriptionFailed("playback", error)?.let(playback.readFailures::failValues)
            },
        )

    /** Where playback is, for Media3, which moves the position on itself. */
    private fun playbackTimeline(scope: CoroutineScope) =
        ScreenSubscription(
            appHandle.playbackArea.subscribePlaybackTimeline().let { pulled(it::next, it::cancel) },
            scope,
            onValue = playback::applyTimeline,
            onError = { error -> subscriptionFailed("playback timeline", error)?.let(messages::show) },
        )

    /**
     * What a failed read of a live [subscription] shows in place of its last
     * value, or null when core says there is nothing to show — a cancellation.
     */
    private fun subscriptionFailed(
        subscription: String,
        error: uniffi.bae_bridge_shared.BridgeException,
    ): DisplayError? {
        logger.error("the $subscription subscription failed", error)
        val shown = runtime.errors.display(error)
        if (shown == null) logger.debug("the $subscription subscription was cancelled; its value stays")
        return shown
    }

    /** The sync activity's read [read] failed: the Activity sheet lists it unless it is a cancellation. */
    private fun failedActivityRead(
        name: String,
        read: SyncActivityStore.Read,
        error: uniffi.bae_bridge_shared.BridgeException,
    ) {
        subscriptionFailed(name, error)?.let { stores.syncActivity.fail(read, it) }
    }

    /**
     * The person dismissed the playback failure's snackbar: core clears the failure, and [playbackFailure] holds
     * none once the values say so. When dismissing fails, the app shows a snackbar with Retry.
     */
    fun dismissPlaybackFailure() {
        messages.perform("dismissPlaybackFailure") { appHandle.playbackArea.dismissPlaybackFailure() }
    }

    /** A cast whose link was lost while the picker is closed: told wherever the person is. */
    private fun announceCastEnded(ended: uniffi.bae_bridge_playback.BridgeRemotePlayback.Ended) {
        if (cast.pickerOpen) return
        messages.show(appContext.castEndedFailure(ended))
    }

    /**
     * Update the widget on every change of track or of playing. The widget draws what this session's
     * player plays ([fm.bae.app.session.widgetContent]), from the same [BaeCorePlayer.nowPlaying] and
     * [BaeCorePlayer.isPlaying] the in-app bar reads. Position ticks don't change these flows, so
     * `distinctUntilChanged` updates the widget only when the track or the play state changes.
     */
    private fun observeNowPlayingForWidget(scope: CoroutineScope) {
        widgetJob =
            scope.launch {
                combine(playback.nowPlaying, playback.isPlaying) { nowPlaying, isPlaying -> nowPlaying to isPlaying }
                    .distinctUntilChanged()
                    .collect { NowPlayingWidget().updateAll(appContext) }
            }
    }

    /**
     * Stop the session service, close the library — saving where playback was,
     * then stopping sync and closing its store before the core's runtime ends —
     * and release the [appHandle]. Called when a different library is opened so
     * the old session doesn't leak its handle. The close blocks until it's done,
     * so it runs off the main thread, and the library is closed when this
     * returns. Each step it runs is written to [closing]'s stream, when a
     * screen shows the close.
     *
     * A cancel of the caller doesn't stop the close: the holder has already
     * dropped this session, so nothing else would close its library.
     */
    suspend fun dispose(closing: BridgeLibraryClosing?) =
        withContext(NonCancellable) {
            stopSessionServices()
            try {
                withContext(Dispatchers.IO) { appHandle.closeLibrary(closing) }
            } finally {
                release()
            }
        }

    /**
     * Release the [appHandle] off the main thread: releasing it closes a
     * library still open, and after a removal waits for the core's runtime to
     * end, both blocking until done.
     */
    private suspend fun release() = withContext(Dispatchers.IO) { appHandle.close() }

    /**
     * Detach everything that reaches the handle, then redraw the widget, which
     * shows no track once no library is open. The holder has already stopped
     * offering this session as the current one.
     */
    private suspend fun stopSessionServices() {
        // No screen of this library may still take a tap.
        shownScreens.first { it == 0 }
        // Then: a release must never reach the handle once it closes.
        memoryRelease?.stop()
        memoryRelease = null
        sortLanguage?.stop()
        sortLanguage = null
        browserPages.cancel()
        libraryQueries.cancel()
        person.stop()
        // Detach the audio-focus listener + becoming-noisy receiver: they call
        // appHandle.playbackArea.pause()/resume() on their own (system-driven, no user
        // action), so they must stop touching the handle before it's closed. The
        // service's onDestroy releases the MediaSession but not the player (the
        // player outlives the service), so this is the only place the player's
        // system hooks come off — do it before close().
        playback.closeSession()
        widgetJob?.cancel()
        widgetJob = null
        screenSubscriptions.forEach(ScreenSubscription<*>::stop)
        screenSubscriptions.clear()
        streamFeeds.forEach(LatestFeed::cancel)
        streamFeeds.clear()
        appContext.stopService(Intent(appContext, PlaybackService::class.java))
        NowPlayingWidget().updateAll(appContext)
    }
}

data class OpenLibraryRuntime(
    val playback: BaeCorePlayer,
    /** The session's scope, whose bug handler reports any failure nothing caught. */
    val scope: CoroutineScope,
    val messages: SessionMessages,
    val bugs: BugReports,
    /** How the session words a failure it shows. */
    val errors: ErrorDisplays,
    val newCancellation: () -> BridgeCancellation,
    val imageDispatchers: LibraryImageDispatchers,
)

/** Where the open library fetches and decodes its images and zoom tiles. */
data class LibraryImageDispatchers(
    val images: CoroutineDispatcher,
    val tiles: CoroutineDispatcher,
)
