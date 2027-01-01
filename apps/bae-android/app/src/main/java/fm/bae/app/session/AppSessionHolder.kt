package fm.bae.app.session

import android.content.Context
import android.os.Looper
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ProcessLifecycleOwner
import fm.bae.app.BaeLogger
import fm.bae.app.CoreWaits
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.R
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.creditLineText
import fm.bae.app.data.LibraryClosingSteps
import fm.bae.app.data.LibraryHome
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LibrarySetupProgress
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.data.SessionMessages
import fm.bae.app.data.homeNow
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
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeScreen
import uniffi.bae_bridge.BridgeTelemetryEvent
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge.bridgeRecoveryLines
import uniffi.bae_bridge_settings.BridgeStoreKeyState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_sync.BridgeCopyReset

private const val TAG = "bae.AppSessionHolder"
private val logger = BaeLogger(TAG)

/** A device reset ready to confirm, and the `Core` table key of the warning the person accepts first. */
data class PreparedReset(
    val reset: BridgeDeviceReset,
    val warningKey: String,
)

/**
 * One reset of this device's copy of [libraryId], which [confirm] runs. [notice] shows over the library once it opens:
 * core's word on what a reset of a copy behind another installation did not keep, null for a reset the person chose.
 * [shownBefore] is the failure the screen showed, which it shows again when this run ends with nothing to show, as
 * when the person closed a sign-in page; null for a run that follows no failure. [from] is where the library is loaded
 * from, null where the app has not read it.
 */
class DeviceResetRun(
    val libraryId: String,
    val from: LibraryHome?,
    val notice: DisplayError? = null,
    val shownBefore: ScreenFailure? = null,
    val confirm: suspend (BridgeLibrarySetup) -> BridgeBootstrapResult,
)

/** The first sentence of a copy's reset notice: core's [cloudKey] for a cloud, or the one that names the computer. */
private fun Context.copyResetIntro(
    cloudKey: String,
    from: LibraryHome,
): String =
    when (from) {
        LibraryHome.Cloud -> coreString(cloudKey)
        is LibraryHome.Computer -> getString(R.string.copy_reset_from_computer, from.name)
    }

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

    /**
     * List this device's local libraries as [list] answers, publish the listing to [libraries], and return its
     * libraries. When the listing fails, this function publishes the failure to [libraries] and throws it, so callers
     * can show the error instead of taking it for an empty device.
     */
    private suspend fun listLibraries(
        context: Context,
        list: suspend () -> BridgeLibraryListing,
    ): List<BridgeLibrary> {
        val result =
            try {
                list()
            } catch (e: BridgeException) {
                // A cancelled listing found nothing out, so the last one stands.
                val shown = context.displayError(e)
                if (shown == null) {
                    logger.debug("listing libraries was cancelled; the last listing stands")
                } else {
                    discovered.fail(shown)
                }
                throw e
            }
        discovered.replaceAll(result)
        return result.libraries
    }

    /** List this device's libraries again, after the last listing failed. */
    suspend fun reloadLibraries(context: Context) {
        val app = context.applicationContext as BaeApp
        app.coreWaits.during("reloadLibraries") { refreshLibraries(app.host, context) }
    }

    /**
     * Publish a fresh listing and open the first library, or onboard when the
     * device has none. A removal an earlier run left with files to delete
     * shows first, as [AppScreen.RemovalIncomplete]; one that stopped before
     * the store was deleted shows on the library that opens. A failed listing
     * surfaces as
     * [AppScreen.Failed] rather than an empty device, so the person isn't
     * invited to restore a duplicate library on top of one that already
     * exists. A cancelled listing shows nothing and lands on onboarding, as
     * macOS lands on its welcome.
     */
    suspend fun openDiscoveredOrOnboard(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        onScreen(AppScreen.Loading(AppScreen.LoadingWork.FINDING_LIBRARIES))
        val app = context.applicationContext as BaeApp
        val host = app.host
        var notice: DisplayError? = null
        val remaining =
            try {
                val unfinished = host.unfinishedRemoval()
                if (unfinished != null) {
                    logger.error("a library removal didn't finish", unfinished.error)
                    if (unfinished.filesRemain) {
                        onScreen(context.removalIncomplete(unfinished))
                        return
                    }
                    notice = context.displayError(unfinished.error)
                }
                listLibraries(context, app.libraries::initialLibraries)
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                logger.error("listing libraries failed", e)
                val shown = context.displayError(e)
                onScreen(
                    if (shown == null) {
                        AppScreen.Onboarding
                    } else {
                        AppScreen.Failed(ScreenFailure(FailedStep.LibraryList, shown))
                    },
                )
                return
            }
        val next = remaining.firstOrNull()
        if (next == null) {
            onScreen(AppScreen.Onboarding)
        } else {
            val stopped = notice
            openLibrary(context, next.id) { screen ->
                if (stopped != null && screen is AppScreen.LibraryOpen) screen.session.messages.show(stopped)
                onScreen(screen)
            }
        }
    }

    /**
     * Open [libraryId]: reuse the open session if it's already this library,
     * else open it off-main and install it in place of any other open session.
     * Emits the resulting screen through [onScreen] on the main thread. A
     * cancelled open shows nothing and stays on the library already open, or
     * onboarding when none is.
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
        (context.applicationContext as BaeApp).coreWaits.during("openLibrary") {
            openLibraryCounted(context, libraryId, onScreen)
        }
    }

    private suspend fun openLibraryCounted(
        context: Context,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
    ) {
        current?.let { open ->
            if (open.libraryId == libraryId) {
                onScreen(AppScreen.LibraryOpen(open))
                return
            }
        }
        val app = context.applicationContext as BaeApp
        try {
            val handle =
                LibraryOpenProgress(app.libraries.newOpening(), appScope.counting(app), app.bugs).use { progress ->
                    onScreen(AppScreen.Opening(progress.steps))
                    openOffMain {
                        // The "Restore on launch" preference (default on): off
                        // starts with nothing in playback; the core keeps the
                        // resume row current either way.
                        app.libraries.open(libraryId, RestorePlaybackPref.load(context), progress.opening)
                    }
                }
            val session = installSession(libraryId, handle, app.diagnostics, context, onScreen)
            // Core now marks this library as active, so list the libraries again for the Libraries screen.
            refreshLibraries(app.host, context)
            onScreen(AppScreen.LibraryOpen(session))
        } catch (e: CancellationException) {
            // A newer openLibrary (or leaving the screen) cancelled us; let it
            // propagate so cooperative cancellation works and we don't report a
            // spurious Failed over the open that superseded us.
            throw e
        } catch (e: BridgeOpenException) {
            logger.error("opening library $libraryId failed", e)
            when (e) {
                is BridgeOpenException.ReplacementUnfinished -> {
                    finish(context, app.coreWaits, libraryId, e.by, onScreen)
                }

                is BridgeOpenException.ResetFromCloud -> {
                    showFailedOpen(context, libraryId, e.error, OpenFailureOffer.RESET_FROM_CLOUD, onScreen)
                }

                is BridgeOpenException.DeletionUnfinished -> {
                    showFailedOpen(context, libraryId, e.error, OpenFailureOffer.FINISH_REMOVAL, onScreen)
                }

                // installSession unlocks a locked store key as the library opens; a keychain that refused the
                // key before then fails the open, which a Retry runs again.
                is BridgeOpenException.KeychainLocked, is BridgeOpenException.Failed -> {
                    showFailedOpen(context, libraryId, e.failure, OpenFailureOffer.NOTHING, onScreen)
                }
            }
        } catch (e: BridgeException) {
            // The library opened, and reading its first values failed: the open failed with nothing to recover.
            logger.error("opening library $libraryId failed", e)
            showFailedOpen(context, libraryId, e, OpenFailureOffer.NOTHING, onScreen)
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
                AppScreen.openFailed(libraryId, discovered.homeOf(libraryId), offer, shown, current).also { screen ->
                    if (screen is AppScreen.LibraryOpen) screen.session.messages.show(shown)
                }
            },
        )
    }

    /**
     * Finish the reset or restore of [libraryId] that stopped partway, which
     * [by] names, from what core kept: it needs nothing from the person, and
     * only it opens the library. A reset runs at once; a restore runs on the
     * screen that finishes it, which begins at once and takes the person's
     * current restore code too.
     */
    suspend fun finish(
        context: Context,
        coreWaits: CoreWaits?,
        libraryId: String,
        by: BridgeReplacedBy,
        onScreen: (AppScreen) -> Unit,
    ) {
        when (by) {
            BridgeReplacedBy.RESET -> finishReset(context, coreWaits, libraryId, onScreen)
            BridgeReplacedBy.RESTORE -> onScreen(AppScreen.RestoreUnfinished(libraryId))
        }
    }

    /**
     * Open what a restore, a join or a device reset produced, on the handle it
     * carries: the store is already open, so it is never reopened by id. A
     * failure after the store was published opens it all the same and shows
     * the failure. [notice], when there is one, shows over the opened
     * library. An open that was cancelled shows nothing and stays on the
     * library already open, or onboarding when none is.
     */
    suspend fun openBootstrapped(
        context: Context,
        coreWaits: CoreWaits?,
        result: BridgeBootstrapResult,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        coreWaits.during("openBootstrapped") {
            openBootstrappedCounted(context, result, notice, onScreen)
        }
    }

    private suspend fun openBootstrappedCounted(
        context: Context,
        result: BridgeBootstrapResult,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        val (library, failure) =
            when (result) {
                is BridgeBootstrapResult.Opened -> result.library to null

                is BridgeBootstrapResult.Published -> result.library to result.error

                BridgeBootstrapResult.Declined,
                BridgeBootstrapResult.JoinRequestSent,
                is BridgeBootstrapResult.CallUnderWay,
                BridgeBootstrapResult.SavedCodeRemoved,
                -> error("a bootstrap that opened no library has nothing to open: $result")
            }
        onScreen(AppScreen.Loading(AppScreen.LoadingWork.OPENING))
        val app = context.applicationContext as BaeApp
        val session =
            try {
                openPrepared(library, app.diagnostics, context, onScreen)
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
        session.messages.show(failure?.let(context::displayError))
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

    private suspend fun openPrepared(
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

    /** The reset for [libraryId], whose warning the caller shows before confirming it. */
    fun prepareDeviceReset(
        context: Context,
        libraryId: String,
    ): PreparedReset {
        val host = (context.applicationContext as BaeApp).host
        return PreparedReset(
            host.prepareDeviceReset(libraryId, deviceName(context)),
            bridgeRecoveryLines().resetWarning,
        )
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
        val from = session.configStore.homeNow
        val notice =
            reset.notice?.let { notice ->
                val text =
                    (listOf(context.copyResetIntro(notice.introKey, from)) + notice.counts.map(context::coreString))
                        .joinToString(" ")
                DisplayError(text, detail = null, offersRetry = false)
            }
        val run =
            DeviceResetRun(libraryId, from, notice) { setup ->
                prepareDeviceReset(context, libraryId).reset.confirm(setup)
            }
        resetDevice(context, coreWaits, run, onScreen)
    }

    /**
     * Reset from cloud after the person accepted the warning, without one
     * when core decided the reset, or by signing in again when the provider
     * refused the sign-in of the last one: the open session of that library
     * closes first, then coven loads the library from storage again under a
     * new device id, and the run's notice, when there is one, shows over it. A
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
            val failure = ScreenFailure.resetFailed(error, LocaleErrorDisplays(context), run.notice)
            AppScreen.ResetOffered(run.libraryId, run.from, failure ?: run.shownBefore)
        }
        val result = resetShowing(context, run.libraryId, run.from, onScreen, failed, run.confirm) ?: return
        openBootstrapped(context, coreWaits, result, run.notice, onScreen)
    }

    /**
     * Finish a reset of [libraryId] that stopped partway, from what core
     * kept, with no warning: the person accepted it when the reset began.
     * [refused] is the failure of a finishing whose sign-in the provider
     * refused: this one signs in again and finishes through that sign-in, and
     * the screen shows [refused] again when it ends with nothing to show.
     * The library can't be open. A failed finish shows the screen that
     * finishes it, with why.
     */
    suspend fun finishReset(
        context: Context,
        coreWaits: CoreWaits?,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
        refused: ScreenFailure? = null,
    ) {
        val libraries = (context.applicationContext as BaeApp).libraries
        val failed = { error: BridgeException ->
            val failure = ScreenFailure.resetFailed(error, LocaleErrorDisplays(context), notice = null)
            AppScreen.ResetUnfinished(libraryId, failure ?: refused)
        }
        val result =
            resetShowing(context, libraryId, from = null, onScreen, failed) { setup ->
                // A reset under way goes on whatever is cancelled, and a cancel would stop only a sign-in that still
                // waits, which the person stops by closing the provider's page. So nothing cancels this.
                val cancellation = libraries.newCancellation()
                if (refused == null) {
                    libraries.host.resumeReplacement(libraryId, BridgeReplacedBy.RESET, setup, cancellation)
                } else {
                    libraries.host.finishResetSignedIn(libraryId, setup, cancellation)
                }
            } ?: return
        openBootstrapped(context, coreWaits, result, notice = null, onScreen)
    }

    /**
     * Run [reset] on [libraryId], showing where it stands as
     * [AppScreen.Resetting], and return what it produced for the caller to
     * open. A reset that fails shows the screen [failed] makes of why, and
     * returns null.
     */
    private suspend fun resetShowing(
        context: Context,
        libraryId: String,
        from: LibraryHome?,
        onScreen: (AppScreen) -> Unit,
        failed: (BridgeException) -> AppScreen,
        reset: suspend (BridgeLibrarySetup) -> BridgeBootstrapResult,
    ): BridgeBootstrapResult? {
        val app = context.applicationContext as BaeApp
        val status = mutableStateOf<BridgeBootstrapStatus?>(null)
        onScreen(AppScreen.Resetting(status, steps = null, from))
        return try {
            LibrarySetupStatus.of(app.libraries.newSetup(), appScope, app.bugs).use { setup ->
                onScreen(AppScreen.Resetting(status, setup.steps, from))
                coroutineScope {
                    val following =
                        launch {
                            setup.followStates { state -> status.value = state.status }
                        }
                    try {
                        reset(setup.setup)
                    } finally {
                        following.cancel()
                    }
                }
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("resetting the device for $libraryId failed", e)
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
     * restore code, after another of their devices replaced their keys.
     */
    suspend fun presentDeviceRestore(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val open = checkNotNull(current) { "the Sync page asks for a restore only while its library is open" }
        val from = open.configStore.homeNow
        current = null
        closeForNextScreen(open, context, onScreen)
        onScreen(AppScreen.RestoreOffered(open.libraryId, from))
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
                openDiscoveredOrOnboard(context, onScreen)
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
                openDiscoveredOrOnboard(context, onScreen)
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
            listLibraries(context, host::listLibraries)
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("listing libraries failed", e)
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
