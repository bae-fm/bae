package fm.bae.app.session

import android.content.Context
import android.os.Looper
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ProcessLifecycleOwner
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.counting
import fm.bae.app.creditLineText
import fm.bae.app.data.LibraryClosingSteps
import fm.bae.app.data.LibraryOpenProgress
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
import fm.bae.app.uitest.UiTestLaunch
import fm.bae.app.uitest.initialLibraries
import fm.bae.app.uitest.openLibraryHandle
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.job
import kotlinx.coroutines.launch
import kotlinx.coroutines.plus
import kotlinx.coroutines.withContext
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeScreen
import uniffi.bae_bridge.BridgeTelemetryEvent
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge.bridgeRecoveryLines
import uniffi.bae_bridge.initApp
import uniffi.bae_bridge_settings.BridgeStoreKeyState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeSetupProgress
import uniffi.bae_bridge_sync.BridgeCopyReset

private const val TAG = "bae.AppSessionHolder"
private val logger = BaeLogger(TAG)

/** Lifecycle state for the app root. */
sealed interface AppScreen {
    /** A call in flight, whose screen shows how far it has come. */
    sealed interface InProgress : AppScreen

    /** What the screen waits on, which it names: [work]. */
    data class Loading(
        val work: LoadingWork,
    ) : InProgress

    /** What a loading screen waits on before any step of it runs. */
    enum class LoadingWork {
        /** Reading which libraries this device holds. */
        FINDING_LIBRARIES,

        /** A library opening. */
        OPENING,

        /** The open library closing. */
        CLOSING,

        /** The open library being removed from this device. */
        REMOVING,
    }

    /** A library opening by id, whose [steps] the screen draws once the open runs one. */
    data class Opening(
        val steps: LatestSource<BridgeOpenProgress>,
    ) : InProgress

    /** Finishing removals an earlier run left unfinished, whose [steps] count the removals as they finish. */
    data class FinishingRemovals(
        val steps: LatestSource<BridgeSetupProgress>,
    ) : InProgress

    /**
     * The open library closing, or being removed, as [work] names it, whose
     * [steps] the screen shows as they run.
     */
    data class Closing(
        val steps: LatestSource<BridgeClosingProgress>,
        val work: LoadingWork,
    ) : InProgress

    data object Onboarding : AppScreen

    /**
     * A device reset loading its library from storage again; [status] is
     * where it stands, null before its first report, which only what shows it
     * reads, so a new report changes no screen; and [steps] the counted step it
     * runs, which the stream hands the screen; null before the reset starts.
     */
    data class Resetting(
        val status: State<BridgeBootstrapStatus?>,
        val steps: LatestSource<BridgeBootstrapStep>?,
    ) : InProgress

    data class LibraryOpen(
        val session: OpenLibrary,
    ) : AppScreen

    /**
     * A library that didn't open, or can't sync, and the one call that
     * recovers it: resetting this device, restoring it with the person's
     * current restore code, finishing either when it stopped partway, or
     * finishing its removal.
     */
    sealed interface Recovery : AppScreen {
        val libraryId: String
    }

    /**
     * bae can't open this device's copy as it is, because its data is
     * damaged and the library has storage, or because sync found another
     * installation in this device's place. Resetting loads the library from
     * storage again under a new device id. [error] is why the open or the
     * last reset failed; none after the person cancelled a reset, or when the
     * Sync page offered the reset.
     */
    data class ResetOffered(
        override val libraryId: String,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * Another of the person's devices replaced their keys, so this copy can't
     * send. The library is closed and the person restores it with their
     * current restore code, which registers this device again.
     */
    data class RestoreOffered(
        override val libraryId: String,
    ) : Recovery

    /**
     * A reset of this device's copy of the library stopped partway, and
     * finishing it failed; finishing tries again, and the library opens once
     * it finishes. [error] is why the last attempt failed.
     */
    data class ResetUnfinished(
        override val libraryId: String,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * A restore of this device's copy of the library stopped partway.
     * Finishing it from what core kept begins at once; the person's current
     * restore code finishes it too, and the library opens once it finishes.
     */
    data class RestoreUnfinished(
        override val libraryId: String,
    ) : Recovery

    /**
     * Removing the library from this device stopped partway, after this
     * device began leaving it; it never opens again, and finishing the
     * removal ends it. [error] is why the last attempt failed.
     */
    data class DeletionUnfinished(
        override val libraryId: String,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * A library left its store, but this device's files for it remain, from
     * this run or an earlier one; finishing deletes them. [error] is why the
     * last attempt stopped, none when core says it has nothing to show.
     */
    data class RemovalIncomplete(
        val error: DisplayError?,
    ) : AppScreen

    data class Failed(
        val failure: ScreenFailure,
    ) : AppScreen

    companion object {
        /**
         * The screen the app shows after a failed open of [libraryId], one for each [offer]. When core says a reset
         * from the cloud loads the library again, it is the reset offer, in place of Retry. When a removal stopped
         * partway, it is the screen that finishes the removal. Otherwise it is [open], the library still open when
         * the open was a switch, whose snackbar shows the failure, or else the failure as [shown].
         */
        fun openFailed(
            libraryId: String,
            offer: OpenFailureOffer,
            shown: DisplayError,
            open: OpenLibrary?,
        ): AppScreen =
            when (offer) {
                OpenFailureOffer.RESET_FROM_CLOUD -> {
                    ResetOffered(libraryId, ScreenFailure(FailedStep.LibraryOpen(libraryId), shown))
                }

                OpenFailureOffer.FINISH_REMOVAL -> {
                    DeletionUnfinished(libraryId, error = null)
                }

                OpenFailureOffer.NOTHING -> {
                    open?.let(::LibraryOpen) ?: Failed(ScreenFailure(FailedStep.LibraryOpen(libraryId), shown))
                }
            }
    }
}

/**
 * What the app offers after a failed open that it shows, as the case of [BridgeOpenException] says. A reset or
 * restore that stopped partway has no offer: the app finishes it at once and never shows it as a failed open.
 */
enum class OpenFailureOffer {
    /** Reset from cloud loads the library again, so the app offers it in place of Retry. */
    RESET_FROM_CLOUD,

    /** A removal stopped partway, so the app offers finishing it. */
    FINISH_REMOVAL,

    /** Core names nothing that recovers the library. */
    NOTHING,
}

/** A device reset ready to confirm, and the `Core` table key of the warning the person accepts first. */
data class PreparedReset(
    val reset: BridgeDeviceReset,
    val warningKey: String,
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

    /**
     * List [host]'s local libraries, with the library [uiTestLaunch] creates
     * when there are none, publish the listing to [libraries], and return its
     * libraries. When the listing fails, this function publishes
     * the failure to [libraries] and throws it, so callers can show the error
     * instead of taking it for an empty device.
     */
    private suspend fun listLibraries(
        host: BridgeHost,
        context: Context,
        uiTestLaunch: UiTestLaunch? = null,
    ): List<BridgeLibrary> {
        val result =
            try {
                initialLibraries(host, uiTestLaunch)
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
                        onScreen(AppScreen.RemovalIncomplete(context.displayError(unfinished.error)))
                        return
                    }
                    notice = context.displayError(unfinished.error)
                }
                listLibraries(host, context, app.uiTestLaunch)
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
                LibraryOpenProgress(app.host, appScope.counting(app), app.bugs).use { progress ->
                    onScreen(AppScreen.Opening(progress.steps))
                    withContext(Dispatchers.IO) {
                        // The "Restore on launch" preference (default on): off
                        // starts with nothing in playback; the core keeps the
                        // resume row current either way.
                        openLibraryHandle(
                            libraryId,
                            RestorePlaybackPref.load(context),
                            app.host,
                            progress.opening,
                            app.uiTestLaunch,
                        )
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
                    finish(context, libraryId, e.by, onScreen)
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
                AppScreen.openFailed(libraryId, offer, shown, current).also { screen ->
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
        libraryId: String,
        by: BridgeReplacedBy,
        onScreen: (AppScreen) -> Unit,
    ) {
        when (by) {
            BridgeReplacedBy.RESET -> finishReset(context, libraryId, onScreen)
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
        result: BridgeBootstrapResult,
        notice: DisplayError?,
        onScreen: (AppScreen) -> Unit,
    ) {
        (context.applicationContext as BaeApp).coreWaits.during("openBootstrapped") {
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
                BridgeBootstrapResult.CallUnderWay,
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
            withContext(Dispatchers.IO) {
                library.open(RestorePlaybackPref.load(context))
            }
        return installSession(library.libraryId(), handle, diagnostics, context, onScreen)
    }

    /** Close [open], showing its steps as [AppScreen.Closing] until it has closed. */
    private suspend fun closeShowing(
        open: OpenLibrary,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        LibraryClosingSteps(app.host, appScope.counting(app), app.bugs).use { closing ->
            onScreen(AppScreen.Closing(closing.steps, AppScreen.LoadingWork.CLOSING))
            open.dispose(closing.closing)
        }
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

    /** [resetDevice] from the screen that offered it: a failed reset shows that screen again with why. */
    suspend fun resetOffered(
        context: Context,
        libraryId: String,
        reset: BridgeDeviceReset,
        onScreen: (AppScreen) -> Unit,
    ) = resetDevice(context, libraryId, reset, onScreen, notice = null)

    /**
     * Core decided [reset]: another installation uses this device's id and this copy is the one behind. Reset
     * [libraryId] at once, without the warning, closing its open session first. Once the library opens again, the
     * reset's notice names the edits and files this copy had not sent and did not keep, when there were any. A failed
     * reset shows the screen that offers it, with why.
     */
    private suspend fun resetCopyBehind(
        context: Context,
        libraryId: String,
        reset: BridgeCopyReset,
        onScreen: (AppScreen) -> Unit,
    ) {
        logger.info("another installation uses this device's id; resetting $libraryId at once")
        val notice =
            reset.notice?.let { notice ->
                val text =
                    (listOf(context.coreString(notice.introKey)) + notice.counts.map(context::coreString))
                        .joinToString(" ")
                DisplayError(text, detail = null, offersRetry = false)
            }
        val prepared = prepareDeviceReset(context, libraryId).reset
        resetDevice(context, libraryId, prepared, onScreen, notice)
    }

    /**
     * Reset from cloud after the person accepted [reset]'s warning, or
     * without one when core decided it: the open session of that library
     * closes first, then coven loads the library from storage again under a
     * new device id, and [notice], when there is one, shows over it. A
     * failed reset shows the screen that offers it, with why; a cancelled
     * one shows that screen with nothing.
     */
    private suspend fun resetDevice(
        context: Context,
        libraryId: String,
        reset: BridgeDeviceReset,
        onScreen: (AppScreen) -> Unit,
        notice: DisplayError?,
    ) {
        current?.takeIf { it.libraryId == libraryId }?.let { open ->
            current = null
            closeShowing(open, context, onScreen)
        }
        val failed = { failure: ScreenFailure? -> AppScreen.ResetOffered(libraryId, failure) }
        val result = resetShowing(context, libraryId, onScreen, failed) { setup -> reset.confirm(setup) } ?: return
        openBootstrapped(context, result, notice, onScreen)
    }

    /**
     * Finish a reset of [libraryId] that stopped partway, from what core
     * kept, with no warning: the person accepted it when the reset began.
     * The library can't be open. A failed finish shows the screen that
     * finishes it, with why.
     */
    suspend fun finishReset(
        context: Context,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
    ) {
        val host = (context.applicationContext as BaeApp).host
        val failed = { failure: ScreenFailure? -> AppScreen.ResetUnfinished(libraryId, failure) }
        val result =
            resetShowing(context, libraryId, onScreen, failed) { setup ->
                // A reset under way goes on whatever is cancelled, so nothing
                // cancels this.
                host.resumeReplacement(libraryId, BridgeReplacedBy.RESET, setup, BridgeCancellation())
            } ?: return
        openBootstrapped(context, result, notice = null, onScreen)
    }

    /**
     * Run [reset] on [libraryId], showing where it stands as
     * [AppScreen.Resetting], and return what it produced for the caller to
     * open. A failed reset shows [failed] with why and returns null; a
     * cancelled one shows it with nothing.
     */
    private suspend fun resetShowing(
        context: Context,
        libraryId: String,
        onScreen: (AppScreen) -> Unit,
        failed: (ScreenFailure?) -> AppScreen,
        reset: suspend (BridgeLibrarySetup) -> BridgeBootstrapResult,
    ): BridgeBootstrapResult? {
        val app = context.applicationContext as BaeApp
        val status = mutableStateOf<BridgeBootstrapStatus?>(null)
        onScreen(AppScreen.Resetting(status, steps = null))
        return try {
            LibrarySetupStatus.of(app.host, appScope, app.bugs).use { setup ->
                onScreen(AppScreen.Resetting(status, setup.steps))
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
            onScreen(failed(context.displayError(e)?.let { ScreenFailure(FailedStep.DeviceReset, it) }))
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
        current = null
        closeShowing(open, context, onScreen)
        onScreen(AppScreen.RestoreOffered(open.libraryId))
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
        (context.applicationContext as BaeApp).coreWaits.during("closeForLibraries") {
            closeShowing(open, context, onScreen)
            reloadLibraries(context)
            onScreen(AppScreen.Onboarding)
        }
    }

    /**
     * Remove [libraryId], which no session has open: open it off the main
     * thread, since core leaves the store from an open library, then remove it,
     * writing the open's steps to [opening] and the removal's to [closing]. The
     * handle is closed whatever the outcome; a removal that failed leaves the
     * library on the device, and one whose files remain carries its own retry.
     */
    suspend fun removeClosedLibrary(
        host: BridgeHost,
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval {
        val handle =
            withContext(Dispatchers.IO) {
                initApp(libraryId, false, host, opening)
            }
        try {
            return handle.removeLibrary(closing)
        } finally {
            withContext(NonCancellable + Dispatchers.IO) { handle.close() }
        }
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
                LibraryClosingSteps(app.host, appScope.counting(app), app.bugs).use { removal ->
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
                onScreen(AppScreen.RemovalIncomplete(context.displayError(removal.removal.error)))
            }
        }
    }

    /** Finish deleting the files of libraries that already left their stores. */
    suspend fun retryRemoval(
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ) {
        val app = context.applicationContext as BaeApp
        try {
            LibrarySetupProgress(app.host, appScope.counting(app), app.bugs).use { finishing ->
                onScreen(AppScreen.FinishingRemovals(finishing.steps))
                app.host.finishRemovals(finishing.setup)
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("finishing the library removal failed", e)
            onScreen(AppScreen.RemovalIncomplete(context.displayError(e)))
            return
        }
        openDiscoveredOrOnboard(context, onScreen)
    }

    /** List the libraries for the Libraries screen; a failure shows there, with Retry, as the listing's state. */
    private suspend fun refreshLibraries(
        host: BridgeHost,
        context: Context,
    ) {
        try {
            listLibraries(host, context)
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("listing libraries failed", e)
        }
    }

    /**
     * Install [handle] as the open session in place of any other. A store whose keys this device's custody doesn't
     * hold opens them from this member's sealed copy before anything reads the library. A debug build counts the
     * session's calls on [handle] and its undelivered changes in the app's [fm.bae.app.CoreWaits], until the session
     * closes [handle]; it counts no wait for a copy reset, which lasts while the library is open.
     */
    private suspend fun installSession(
        libraryId: String,
        handle: AppHandle,
        diagnostics: BridgeDiagnostics,
        context: Context,
        onScreen: (AppScreen) -> Unit,
    ): OpenLibrary {
        val appContext = context.applicationContext as BaeApp
        val counted = appContext.coreWaits.counting(handle)
        val started =
            try {
                if (counted.settingsArea.storeKeyState() == BridgeStoreKeyState.LOCKED) {
                    counted.settingsArea.unlockStoreKey()
                }
                SessionStartSubscriptions.start(counted)
            } catch (e: Exception) {
                // Releasing the handle closes its library, blocking until done, so
                // it runs off the main thread, even when the open was cancelled.
                withContext(NonCancellable + Dispatchers.IO) { counted.close() }
                throw e
            }
        val previous = current
        current = null
        previous?.let { closeShowing(it, context, onScreen) }
        // The session's coroutines report a failure nothing caught as a bug, and count their reads in a debug build.
        val sessionContext = appScope.coroutineContext + appContext.bugs.handler + appContext.coreWaits.readsContext
        val sessionScope = CoroutineScope(sessionContext + SupervisorJob(appScope.coroutineContext.job))
        val errors = LocaleErrorDisplays(appContext)
        val messages = SessionMessages(sessionScope, errors)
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
                    ),
                appContext = appContext,
            )
        current = session
        session.wireUp(sessionScope, started)
        waitForCopyReset(sessionScope, libraryId, handle, appContext, onScreen)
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
        handle: AppHandle,
        context: Context,
        onScreen: (AppScreen) -> Unit,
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
            appScope.launch { resetCopyBehind(context, libraryId, reset, onScreen) }
        }
    }
}
