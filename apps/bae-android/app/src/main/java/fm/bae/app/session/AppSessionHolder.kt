package fm.bae.app.session

import android.content.Context
import android.os.Looper
import androidx.compose.runtime.mutableStateOf
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ProcessLifecycleOwner
import fm.bae.app.BaeLogger
import fm.bae.app.CoreWaits
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.creditLineText
import fm.bae.app.data.LibraryClosingSteps
import fm.bae.app.data.LibraryLoading
import fm.bae.app.data.LibrarySetupProgress
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.data.SessionMessages
import fm.bae.app.deviceName
import fm.bae.app.displayError
import fm.bae.app.during
import fm.bae.app.failure
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.PlaybackSystem
import fm.bae.app.readsContext
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.job
import kotlinx.coroutines.launch
import kotlinx.coroutines.plus
import kotlinx.coroutines.withContext
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeOpened
import uniffi.bae_bridge.BridgePreparedLibrary
import uniffi.bae_bridge.BridgeScreen
import uniffi.bae_bridge.BridgeStartWork
import uniffi.bae_bridge.BridgeStartupAnswer
import uniffi.bae_bridge.BridgeTelemetryEvent
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge_settings.BridgeStoreKeyState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.bridgeResetWords
import uniffi.bae_bridge_sync.BridgeCopyReset

private const val TAG = "bae.AppSessionHolder"
private val logger = BaeLogger(TAG)

/**
 * One reset of this device's copy of [libraryId], which signs in to its provider again first when [signsIn]. [notice] shows over the library once it opens:
 * core's word on what a reset of a copy behind another installation did not keep, null for a reset the person chose.
 * [shownBefore] is the failure the screen showed, which it shows again when this run ends with nothing to show, as
 * when the person closed a sign-in page; null for a run that follows no failure. [from] is where the library is
 * stored, which the run loads it from.
 */
class DeviceResetRun(
    val libraryId: String,
    val from: BridgeStoredAt,
    val signsIn: Boolean,
    val notice: DisplayError? = null,
    val shownBefore: ScreenFailure? = null,
)

/** The scope a call's steps are pulled in: this one, with the waits a debug build counts. */
private fun CoroutineScope.counting(app: BaeApp): CoroutineScope = this + app.coreWaits.readsContext

/**
 * Opens libraries and produces the lifecycle [AppScreen]. Bridge calls run off
 * the main thread; the resulting [OpenLibrary] holds the app-scoped services
 * for the session.
 */
object AppSessionHolder {
    /**
     * Process-lifetime scope the open session's event subscription and poll
     * loops run in. Outlives the Activity so a config change / rotation doesn't
     * cancel them. The `Activity` itself no longer recreates (see the manifest
     * `configChanges`), so this is the one owner of the session's coroutines.
     */
    private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private val discovered = DiscoveredLibraries()

    /** Local libraries on this device, for the Libraries screen. */
    val libraries: StateFlow<LibraryListing> get() = discovered.libraries

    /**
     * The currently open library, if any. Reused across re-opens of the same id.
     * A session stops being current before it starts closing, so nothing that
     * asks for the current session (the widget's play state, its transport
     * taps) reaches one whose handle is closing.
     */
    @Volatile
    private var current: OpenLibrary? = null

    /** The open session whose lifecycle the holder owns, if a library is open. */
    fun currentSession(): OpenLibrary? = current

    /** List this device's libraries again, after the last listing failed. */
    suspend fun reloadLibraries(context: Context) {
        val app = context.applicationContext as BaeApp
        app.coreWaits.during("reloadLibraries") { refreshLibraries(app.host, context) }
    }

    /**
     * Start as core says: open the first library on this device, or show the screen of what keeps one from opening. A
     * removal that stopped before its library was deleted shows on the library that opens. A failed listing shows as
     * [AppScreen.Failed] rather than an empty device, so the person isn't invited to restore a library that is already
     * here; a cancelled one shows nothing and lands on onboarding, as macOS lands on its welcome.
     */
    suspend fun openFirstLibrary(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        app.coreWaits.during("startApp") {
            val started =
                try {
                    showingWork(context, BridgeStartWork.FindingLibraries, onScreen) { restorePlayback, loading ->
                        app.host.startApp(restorePlayback, loading.loading, loading.cancellation)
                    }
                } catch (e: BridgeException) {
                    showFailedListing(context, e, onScreen)
                    return@during
                }
            val notRemoved =
                started.notRemoved?.let { removal ->
                    logger.error("a library removal didn't finish", removal.error)
                    context.displayError(removal.error)
                }
            when (val answer = started.answer) {
                is BridgeStartupAnswer.RemovalUnfinished -> {
                    logger.error("a library removal didn't finish", answer.removal.error)
                    onScreen(context.removalIncomplete(answer.removal))
                }

                is BridgeStartupAnswer.LibrariesNotFound -> {
                    showFailedListing(context, answer.error, onScreen)
                }

                BridgeStartupAnswer.NoLibrary -> {
                    onScreen(AppScreen.Onboarding)
                }

                is BridgeStartupAnswer.Unreadable -> {
                    logger.error("library ${answer.libraryId} can't be read", answer.error)
                    showFailedOpen(context, answer.libraryId, answer.error, OpenFailureOffer.Nothing, onScreen)
                }

                is BridgeStartupAnswer.Opened -> {
                    show(context, answer.libraryId, answer.opened, notRemoved, onScreen)
                }

                is BridgeStartupAnswer.NotOpened -> {
                    showNotOpened(context, answer.libraryId, answer.error, shownBefore = null, onScreen)
                }
            }
        }
    }

    /** Show [failure], why the libraries on this device could not be listed. */
    private fun showFailedListing(
        context: Context,
        failure: BridgeException,
        onScreen: (AppScreen) -> Unit,
    ) {
        logger.error("listing libraries failed", failure)
        val shown = context.displayError(failure)
        onScreen(
            if (shown == null) AppScreen.Onboarding else AppScreen.Failed(ScreenFailure(FailedStep.LibraryList, shown)),
        )
    }

    /**
     * Open [libraryId], its unfinished reset or restore finished first: reuse the open session if it's already this
     * library, else install it in place of any other open session. Emits the resulting screen through [onScreen] on
     * the main thread. A cancelled open shows nothing and stays on the library already open, or onboarding when none
     * is.
     *
     * The session's coroutines run in the holder-owned [appScope], not a caller
     * scope, so a config change can't cancel them and re-opening can't leak the
     * prior handle.
     */
    suspend fun openLibrary(
        context: Context,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        app.coreWaits.during("openLibrary") {
            val open = current
            if (open != null && open.libraryId == libraryId) {
                onScreen(AppScreen.LibraryOpen(open))
                return@during
            }
            openBy(
                context,
                libraryId,
                BridgeStartWork.Opening,
                shownBefore = null,
                onScreen,
            ) { restorePlayback, loading ->
                app.host.openLibrary(libraryId, restorePlayback, loading.loading, loading.cancellation)
            }
        }
    }

    /**
     * Finish the reset of [libraryId] whose sign-in the provider [refused], through a new sign-in, and open it. The
     * reset loads the library [from] where it is stored. The screen shows [refused] again when this ends with nothing
     * to show, as when the person closed the sign-in page.
     */
    suspend fun finishResetSignedIn(
        context: Context,
        libraryId: String,
        from: BridgeStoredAt,
        refused: ScreenFailure,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        app.coreWaits.during("finishResetSignedIn") {
            openBy(
                context,
                libraryId,
                BridgeStartWork.FinishingReset(from),
                refused,
                onScreen,
            ) { restorePlayback, loading ->
                // Nothing cancels this: the person gives up a sign-in by closing the provider's page.
                app.host.finishResetSignedIn(libraryId, restorePlayback, loading.loading, loading.cancellation)
            }
        }
    }

    /** Open [libraryId] through [call], which begins with [first], and show the library or why it did not open. */
    private suspend fun openBy(
        context: Context,
        libraryId: String,
        first: BridgeStartWork,
        shownBefore: ScreenFailure?,
        onScreen: (AppScreen) -> Unit,
        call: suspend (restorePlayback: Boolean, LibraryLoading) -> BridgeOpened,
    ) {
        val opened =
            try {
                showingWork(context, first, onScreen, call)
            } catch (e: BridgeOpenException) {
                showNotOpened(context, libraryId, e, shownBefore, onScreen)
                return
            }
        show(context, libraryId, opened, notice = null, onScreen)
    }

    /**
     * Make [call], a start of the app or an open of a library, and return its answer, showing the screen of each work
     * core says it runs; [first] is the work it begins with. The call restores playback as the person chose.
     *
     * A caller cancelled meanwhile gets the answer too, and then closes the library: only the returned handle can
     * close it. `coroutineScope` checks its caller's cancel as it returns, and would drop the library, so it runs
     * inside [NonCancellable].
     */
    private suspend fun <T> showingWork(
        context: Context,
        first: BridgeStartWork,
        onScreen: (AppScreen) -> Unit,
        call: suspend (restorePlayback: Boolean, LibraryLoading) -> T,
    ): T {
        val app = context.applicationContext as BaeApp
        val libraries = app.libraries
        return LibraryLoading(libraries.newLoading(), libraries.newCancellation(), appScope.counting(app), app.bugs)
            .use { loading ->
                withContext(NonCancellable) {
                    loading.following(first, { onScreen(it.screen(loading)) }) {
                        val restorePlayback = withContext(Dispatchers.IO) { RestorePlaybackPref.load(context) }
                        call(restorePlayback, loading)
                    }
                }
            }
    }

    /** The screen of this work, whose steps [loading] follows. */
    private fun BridgeStartWork.screen(loading: LibraryLoading): AppScreen =
        when (this) {
            BridgeStartWork.FindingLibraries -> {
                AppScreen.Loading(AppScreen.LoadingWork.FINDING_LIBRARIES)
            }

            BridgeStartWork.Opening -> {
                AppScreen.Opening(loading.openSteps)
            }

            is BridgeStartWork.FinishingReset -> {
                AppScreen.Resetting(loading.finishingStatus, loading.finishingSteps, from)
            }

            is BridgeStartWork.FinishingRestore -> {
                AppScreen.RestoreUnfinished(libraryId, RestoreFinishing.Running(loading))
            }
        }

    /** Make the library [opened] of [libraryId] the open session and show it, with [notice] and its warning over it. */
    private suspend fun show(
        context: Context,
        libraryId: String,
        opened: BridgeOpened,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        val session =
            try {
                installSession(libraryId, app.libraries.opened(opened.library), app.diagnostics, context, onScreen)
            } catch (e: BridgeException) {
                // The library opened, and reading its first values failed: the open failed with nothing to recover.
                logger.error("opening library $libraryId failed", e)
                showFailedOpen(context, libraryId, e, OpenFailureOffer.Nothing, onScreen)
                return
            }
        // Core now marks this library as active, so list the libraries again for the Libraries screen.
        refreshLibraries(app.host, context)
        notice?.let(session.messages::show)
        opened.warning?.let { session.messages.show(context.displayError(it)) }
        onScreen(AppScreen.LibraryOpen(session))
    }

    /**
     * Show the screen that core's [failure] to open [libraryId] asks for. [shownBefore] is the failure that shows
     * again when finishing a reset stopped with nothing to show.
     */
    private fun showNotOpened(
        context: Context,
        libraryId: String,
        failure: BridgeOpenException,
        shownBefore: ScreenFailure?,
        onScreen: (AppScreen) -> Unit,
    ) {
        logger.error("opening library $libraryId failed", failure)
        when (failure) {
            is BridgeOpenException.ResetUnfinished -> {
                val words = bridgeResetWords(failure.from)
                val shown = ScreenFailure.resetFailed(failure.error, LocaleErrorDisplays(context), words, notice = null)
                onScreen(AppScreen.ResetUnfinished(libraryId, failure.from, shown ?: shownBefore))
            }

            is BridgeOpenException.RestoreUnfinished -> {
                onScreen(AppScreen.RestoreUnfinished(libraryId, RestoreFinishing.Stopped(failure.error)))
            }

            is BridgeOpenException.ResetOffered -> {
                showFailedOpen(context, libraryId, failure.error, OpenFailureOffer.Reset(failure.from), onScreen)
            }

            is BridgeOpenException.DeletionUnfinished -> {
                showFailedOpen(context, libraryId, failure.error, OpenFailureOffer.FinishRemoval, onScreen)
            }

            // installSession unlocks a locked store key as the library opens; a keychain that refused the
            // key before then fails the open, which a Retry runs again.
            is BridgeOpenException.KeychainLocked, is BridgeOpenException.Failed -> {
                showFailedOpen(context, libraryId, failure.failure, OpenFailureOffer.Nothing, onScreen)
            }
        }
    }

    /**
     * Show [failure], why opening [libraryId] failed, on the screen for [offer], or show the open library or
     * onboarding when core says the failure has nothing to show.
     */
    private fun showFailedOpen(
        context: Context,
        libraryId: String,
        failure: BridgeException,
        offer: OpenFailureOffer,
        onScreen: (AppScreen) -> Unit,
    ) {
        val shown = context.displayError(failure)
        onScreen(
            if (shown == null) {
                openOrOnboarding()
            } else {
                AppScreen.openFailed(libraryId, offer, shown, current).also { screen ->
                    if (screen is AppScreen.LibraryOpen) screen.session.messages.show(shown)
                }
            },
        )
    }

    /**
     * Open what a restore, a join or a device reset produced, on the handle it
     * carries: the store is already open, so it is never reopened by id. A
     * failure after the store was published opens it all the same and shows
     * the failure. [notice], when there is one, shows over the opened
     * library. An open that was cancelled shows nothing and stays on the
     * library already open, or onboarding when none is.
     */
    private suspend fun openPrepared(
        context: Context,
        coreWaits: CoreWaits?,
        prepared: BridgePreparedLibrary,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        coreWaits.during("openPrepared") {
            openPreparedCounted(context, prepared, notice, onScreen)
        }
    }

    /** Open the library that the onboarding's [result] prepared. */
    suspend fun openBootstrapped(
        context: Context,
        coreWaits: CoreWaits?,
        result: BridgeBootstrapResult,
        onScreen: (AppScreen) -> Unit,
    ) {
        val prepared =
            when (result) {
                is BridgeBootstrapResult.Opened -> BridgePreparedLibrary(result.library, warning = null)

                is BridgeBootstrapResult.Published -> BridgePreparedLibrary(result.library, result.error)

                BridgeBootstrapResult.Declined,
                is BridgeBootstrapResult.UnderWay,
                BridgeBootstrapResult.SavedCodeRemoved,
                -> error("a bootstrap that opened no library has nothing to open: $result")
            }
        openPrepared(context, coreWaits, prepared, notice = null, onScreen)
    }

    private suspend fun openPreparedCounted(
        context: Context,
        prepared: BridgePreparedLibrary,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        val library = prepared.library
        onScreen(AppScreen.Loading(AppScreen.LoadingWork.OPENING))
        val app = context.applicationContext as BaeApp
        val session =
            try {
                openSession(library, app.diagnostics, context, onScreen)
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeOpenException) {
                logger.error("opening the restored library failed", e)
                showFailedBootstrappedOpen(context, library.libraryId(), e.failure, onScreen)
                return
            } catch (e: BridgeException) {
                // The library opened, and reading its first values failed.
                logger.error("opening the restored library failed", e)
                showFailedBootstrappedOpen(context, library.libraryId(), e, onScreen)
                return
            }
        refreshLibraries(app.host, context)
        notice?.let { session.messages.show(it) }
        session.messages.show(prepared.warning?.let(context::displayError))
        onScreen(AppScreen.LibraryOpen(session))
    }

    /**
     * Show [failure], why opening [libraryId], which a bootstrap produced, failed, or the library already open or
     * onboarding when core says the failure has nothing to show.
     */
    private fun showFailedBootstrappedOpen(
        context: Context,
        libraryId: String,
        failure: BridgeException,
        onScreen: (AppScreen) -> Unit,
    ) {
        val shown = context.displayError(failure)
        onScreen(
            if (shown == null) {
                openOrOnboarding()
            } else {
                AppScreen.Failed(ScreenFailure(FailedStep.LibraryOpen(libraryId), shown))
            },
        )
    }

    private suspend fun openSession(
        library: OpenedLibrary,
        diagnostics: BridgeDiagnostics,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ): OpenLibrary {
        val handle =
            openOffMain {
                (context.applicationContext as BaeApp).libraries.open(library, RestorePlaybackPref.load(context))
            }
        return installSession(library.libraryId(), handle, diagnostics, context, onScreen)
    }

    /**
     * Close [open], showing its steps as [AppScreen.Closing] until it has closed. A close that fails returns what
     * to show, for the caller to show once it has gone on: core closes the library either way. A caller cancelled
     * meanwhile throws once the library has closed, and goes no further.
     */
    private suspend fun closeShowing(
        open: OpenLibrary,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ): DisplayError? {
        val app = context.applicationContext as BaeApp
        val failure =
            try {
                app.coreWaits.during("closeLibrary") {
                    LibraryClosingSteps(app.libraries.newClosing(), appScope.counting(app), app.bugs).use { closing ->
                        onScreen(AppScreen.Closing(closing.steps, AppScreen.LoadingWork.CLOSING))
                        open.dispose(closing.closing)
                    }
                }
                null
            } catch (e: BridgeException) {
                logger.error("closing library ${open.libraryId} failed", e)
                context.displayError(e)
            }
        currentCoroutineContext().ensureActive()
        return failure
    }

    /**
     * [closeShowing] for a caller that goes on to a screen of no open library: the app's snackbar shows a failed
     * close there.
     */
    private suspend fun closeForNextScreen(
        open: OpenLibrary,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val failure = closeShowing(open, context, onScreen) ?: return
        (context.applicationContext as BaeApp).closeFailures.trySend(failure)
    }

    /**
     * Core decided [reset]: another installation uses this device's id and the copy of [session]'s library is the one
     * behind. Reset that library at once, without the warning, closing [session] first. Once the library opens again,
     * the reset's notice names the edits and files this copy had not sent and did not keep, when there were any. A
     * failed reset shows the screen that offers it, with why. A session that the person is already leaving resets
     * nothing: core decides again when its library next opens.
     */
    private suspend fun resetCopyBehind(
        context: Context,
        coreWaits: CoreWaits?,
        session: OpenLibrary,
        reset: BridgeCopyReset,
        onScreen: (AppScreen) -> Unit,
    ) {
        val libraryId = session.libraryId
        if (current !== session) {
            logger.info("another installation uses this device's id; $libraryId is closing, so nothing resets it")
            return
        }
        logger.info("another installation uses this device's id; resetting $libraryId at once")
        val notice =
            reset.notice?.let { notice ->
                val text =
                    (
                        listOf(
                            context.coreString(notice.intro),
                        ) + notice.counts.map(context::coreString)
                    ).joinToString(" ")
                DisplayError(text, detail = null, offersRetry = false)
            }
        val run = DeviceResetRun(libraryId, reset.from, signsIn = false, notice)
        resetDevice(context, coreWaits, run, onScreen)
    }

    /**
     * Reset this device's copy after the person accepted the warning, without one
     * when core decided the reset, or by signing in again when the provider
     * refused the sign-in of the last one: the open session of that library
     * closes first, then coven loads the library again from where it is stored
     * under a new device id, and the run's notice, when there is one, shows over it. A
     * failed reset shows the screen that offers it, with why, and keeps the
     * notice for the next try; a cancelled one shows that screen with the
     * run's [DeviceResetRun.shownBefore].
     */
    suspend fun resetDevice(
        context: Context,
        coreWaits: CoreWaits?,
        run: DeviceResetRun,
        onScreen: (AppScreen) -> Unit,
    ) {
        current?.takeIf { it.libraryId == run.libraryId }?.let { open ->
            current = null
            closeForNextScreen(open, context, onScreen)
        }
        val failed = { error: BridgeException ->
            val failure = failedReset(run, error, context)
            AppScreen.ResetOffered(run.libraryId, run.from, failure ?: run.shownBefore)
        }
        val result = resetShowing(context, run, onScreen, failed) ?: return
        openPrepared(context, coreWaits, result, run.notice, onScreen)
    }

    /** What the screen of [run] says once it failed with [error]; null when core says there is nothing to show. */
    private fun failedReset(
        run: DeviceResetRun,
        error: BridgeException,
        context: Context,
    ): ScreenFailure? =
        ScreenFailure.resetFailed(error, LocaleErrorDisplays(context), bridgeResetWords(run.from), run.notice)

    /**
     * Do [run], showing where it stands as [AppScreen.Resetting], and return
     * what it produced for the caller to open. A reset that fails shows the
     * screen [failed] makes of why, and returns null.
     */
    private suspend fun resetShowing(
        context: Context,
        run: DeviceResetRun,
        onScreen: (AppScreen) -> Unit,
        failed: (BridgeException) -> AppScreen,
    ): BridgePreparedLibrary? {
        val app = context.applicationContext as BaeApp
        val status = mutableStateOf<BridgeBootstrapStatus?>(null)
        onScreen(AppScreen.Resetting(status, steps = null, run.from))
        return try {
            LibrarySetupStatus.of(app.libraries.newSetup(), appScope, app.bugs).use { setup ->
                onScreen(AppScreen.Resetting(status, setup.steps, run.from))
                coroutineScope {
                    val following =
                        launch {
                            setup.followStates { state -> status.value = state.status }
                        }
                    try {
                        val name = deviceName(context)
                        if (run.signsIn) {
                            // Nothing cancels this: the person gives up a sign-in by closing the provider's page.
                            val cancellation = app.libraries.newCancellation()
                            app.host.resetDeviceSignedIn(run.libraryId, name, setup.setup, cancellation)
                        } else {
                            app.host.resetDevice(run.libraryId, name, setup.setup)
                        }
                    } finally {
                        following.cancel()
                    }
                }
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("resetting the device for ${run.libraryId} failed", e)
            onScreen(failed(e))
            null
        }
    }

    /**
     * Leave a recovery screen without running its call: back to the open
     * library, or, with none open, to onboarding, since that library opens
     * only once its call runs.
     */
    fun leaveRecovery(onScreen: (AppScreen) -> Unit) {
        onScreen(openOrOnboarding())
    }

    /** The open library, or onboarding when none is open. */
    private fun openOrOnboarding(): AppScreen = current?.let { AppScreen.LibraryOpen(it) } ?: AppScreen.Onboarding

    /**
     * Close the open library and offer restoring it with the person's current
     * restore code, after another of their devices replaced their keys. The
     * screen says [warning], what the restore does to this copy.
     */
    suspend fun presentDeviceRestore(
        context: Context,
        warning: BridgeMessage,
        onScreen: (AppScreen) -> Unit,
    ) {
        val open = checkNotNull(current) { "the Sync page asks for a restore only while its library is open" }
        current = null
        closeForNextScreen(open, context, onScreen)
        onScreen(AppScreen.RestoreOffered(open.libraryId, warning))
    }

    /**
     * Close the open library and show the libraries on this device, where one
     * is removed: what a library that removed this device offers.
     */
    suspend fun closeForLibraries(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val open = checkNotNull(current) { "the libraries are offered from an open library" }
        current = null
        closeForNextScreen(open, context, onScreen)
        reloadLibraries(context)
        onScreen(AppScreen.Onboarding)
    }

    /**
     * Finish removing [libraryId], whose removal stopped partway: core tells
     * the library's other devices this one left, if it hadn't, then deletes
     * its copy. Then the next library opens, or onboarding when none remain.
     * A failure stays on the screen that finishes it, with why.
     */
    suspend fun finishDeletion(
        context: Context,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        val removal =
            try {
                LibraryClosingSteps(app.libraries.newClosing(), appScope.counting(app), app.bugs).use { removal ->
                    onScreen(AppScreen.Closing(removal.steps, AppScreen.LoadingWork.REMOVING))
                    app.host.finishDeletion(libraryId, removal.closing)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                logger.error("finishing the removal of library $libraryId failed", e)
                onScreen(
                    AppScreen.DeletionUnfinished(
                        libraryId,
                        ScreenFailure(FailedStep.Removal, context.displayError(e)),
                    ),
                )
                return
            }
        when (removal) {
            BridgeLibraryRemoval.Removed -> {
                openFirstLibrary(context, onScreen)
            }

            is BridgeLibraryRemoval.Unfinished -> {
                logger.error("library $libraryId left its store but its files remain", removal.removal.error)
                onScreen(context.removalIncomplete(removal.removal))
            }
        }
    }

    /** Finish deleting the files of libraries that already left their stores. */
    suspend fun retryRemoval(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        val finished =
            LibrarySetupProgress(app.libraries.newSetup(), appScope.counting(app), app.bugs).use { finishing ->
                onScreen(AppScreen.FinishingRemovals(finishing.steps))
                app.host.finishRemovals(finishing.setup)
            }
        when (finished) {
            BridgeLibraryRemoval.Removed -> {
                openFirstLibrary(context, onScreen)
            }

            is BridgeLibraryRemoval.Unfinished -> {
                logger.error("finishing the library removal failed", finished.removal.error)
                onScreen(context.removalIncomplete(finished.removal))
            }
        }
    }

    /** List the libraries for the Libraries screen; a failure shows there, with Retry, as the listing's state. */
    private suspend fun refreshLibraries(
        host: BridgeHostInterface,
        context: Context,
    ) {
        try {
            discovered.replaceAll(host.listLibraries())
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("listing libraries failed", e)
            // A cancelled listing found nothing out, so the last one stands.
            context.displayError(e)?.let(discovered::fail)
        }
    }

    /**
     * Install [opened] as the open session in place of any other. A store whose keys this device's custody doesn't
     * hold opens them from this member's sealed copy before anything reads the library. A debug build counts the
     * session's calls on [opened] and its undelivered changes in the app's [fm.bae.app.CoreWaits], until the session
     * closes its handle; it counts no wait for a copy reset, which lasts while the library is open.
     *
     * A failure or a cancel before the session is installed, a cancel that came while the library opened included,
     * closes [opened]'s library. A failed close of the replaced library shows over the new session.
     */
    private suspend fun installSession(
        libraryId: String,
        opened: OpenedApp,
        diagnostics: BridgeDiagnostics,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ): OpenLibrary {
        val appContext = context.applicationContext as BaeApp
        val counted = opened.forSession()
        var replacedCloseFailure: DisplayError? = null
        val started =
            try {
                currentCoroutineContext().ensureActive()
                if (counted.settingsArea.storeKeyState() == BridgeStoreKeyState.LOCKED) {
                    counted.settingsArea.unlockStoreKey()
                }
                val subscriptions = SessionStartSubscriptions.start(counted)
                current?.let { previous ->
                    current = null
                    replacedCloseFailure = closeShowing(previous, context, onScreen)
                }
                subscriptions
            } catch (e: Exception) {
                // Releasing the handle closes its library, blocking until done, so
                // it runs off the main thread, even when the open was cancelled.
                withContext(NonCancellable + Dispatchers.IO) { counted.close() }
                throw e
            }
        // The session's coroutines report a failure nothing caught as a bug, and count their reads in a debug build.
        val sessionContext = appScope.coroutineContext + appContext.bugs.handler + appContext.coreWaits.readsContext
        val sessionScope = CoroutineScope(sessionContext + SupervisorJob(appScope.coroutineContext.job))
        val errors = LocaleErrorDisplays(appContext)
        val messages = SessionMessages(sessionScope, errors)
        replacedCloseFailure?.let(messages::show)
        val session =
            OpenLibrary(
                libraryId = libraryId,
                appHandle = counted,
                diagnostics = diagnostics,
                stores = started.stores(),
                runtime =
                    OpenLibraryRuntime(
                        playback =
                            BaeCorePlayer(
                                applicationLooper = Looper.getMainLooper(),
                                appHandle = counted,
                                system = playbackSystem(appContext),
                                creditLineText = appContext::creditLineText,
                                scope = sessionScope,
                            ),
                        scope = sessionScope,
                        messages = messages,
                        bugs = appContext.bugs,
                        errors = errors,
                        newCancellation = appContext.libraries::newCancellation,
                        imageDispatchers = appContext.libraryImageDispatchers(),
                    ),
                appContext = appContext,
            )
        current = session
        session.wireUp(sessionScope, started)
        waitForCopyReset(sessionScope, libraryId, opened.raw) { reset ->
            resetCopyBehind(appContext, appContext.coreWaits, session, reset, onScreen)
        }
        diagnostics.event(BridgeTelemetryEvent.ScreenOpened(BridgeScreen.LIBRARY))
        return session
    }

    /**
     * The app's playback system: its audio focus, the service that keeps the process alive while a library plays,
     * and whether the app shows on screen.
     */
    private fun playbackSystem(app: BaeApp): PlaybackSystem =
        PlaybackSystem(
            app,
            app.audioFocus,
            PlaybackService::class.java,
            isAppForeground = {
                ProcessLifecycleOwner
                    .get()
                    .lifecycle.currentState
                    .isAtLeast(Lifecycle.State.STARTED)
            },
        )

    /**
     * Wait, in [sessionScope], for core to decide that [libraryId]'s copy is behind and must reset, which core
     * decides at most once for the open library [handle], and run the reset in the app's scope: the reset closes the
     * session, which ends [sessionScope]. A library that closes first ends the wait with nothing to show; any other
     * failure of the wait reaches [sessionScope]'s handler, which reports it as a bug.
     */
    private fun waitForCopyReset(
        sessionScope: CoroutineScope,
        libraryId: String,
        handle: AppHandleInterface,
        onCopyBehind: suspend (BridgeCopyReset) -> Unit,
    ) {
        sessionScope.launch {
            val reset =
                try {
                    handle.sync().copyReset()
                } catch (e: BridgeException.Cancelled) {
                    logger.debug("the wait for a copy reset of $libraryId ended because its library closed", e)
                    return@launch
                } catch (e: BridgeException.ShuttingDown) {
                    logger.debug("the wait for a copy reset of $libraryId ended because bae is shutting down", e)
                    return@launch
                }
            appScope.launch { onCopyBehind(reset) }
        }
    }
}
