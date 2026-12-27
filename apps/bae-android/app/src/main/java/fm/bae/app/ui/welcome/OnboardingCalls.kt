package fm.bae.app.ui.welcome

import android.content.Context
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.deviceName
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeUnfinishedRestore
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeReplacedBy

/**
 * A restore, join or pairing for [from], ready for core to run: [start] runs it,
 * and [stop] stops it. A join or pairing has a [control], which holds its checks
 * for approval while its waiting screen shows. A restore over this device's copy
 * reports the open it runs in [opening].
 */
internal class OnboardingCall(
    val from: OnboardingStep.Attempt,
    val stop: () -> Unit,
    val control: BridgeJoinControl? = null,
    val opening: LibraryOpenProgress? = null,
    val start: suspend (BridgeLibrarySetup) -> BridgeBootstrapResult,
)

/** A [call] core runs, saying where it stands through [setup]. */
internal class RunningCall(
    val call: OnboardingCall,
    private val setup: LibrarySetupStatus,
) : AutoCloseable {
    private val reported = mutableStateOf<BridgeBootstrapState?>(null)

    /** Core's latest report of where the call stands, null until the first arrives. */
    val state: State<BridgeBootstrapState?> = reported
    val steps: LatestSource<BridgeBootstrapStep> get() = setup.steps
    val openSteps: LatestSource<BridgeOpenProgress>? get() = call.opening?.steps

    /** Run the call, following its states until it answers. */
    suspend fun answer(): BridgeBootstrapResult =
        coroutineScope {
            val following = launch { setup.followStates { reported.value = it } }
            try {
                call.start(setup.setup)
            } finally {
                following.cancel()
            }
        }

    override fun close() {
        setup.close()
        call.opening?.close()
    }
}

/**
 * The restores, joins and pairings onboarding asks of core, and the one that
 * runs: what stops it, and whether its waiting screen shows.
 */
internal class OnboardingCalls(
    private val context: Context,
    private val core: OnboardingCore,
) {
    private var running: RunningCall? = null

    /**
     * Whether the running join's waiting screen shows. A join control made
     * while it does starts held, and core holds the join's frequent checks
     * for approval exactly as long as this says so.
     */
    private var waitingScreenShown = false

    /** Finish the restore over this device's copy that stopped partway, from what core kept. */
    fun finishRestore(entry: RestoreOver): OnboardingCall {
        val cancellation = core.calls.newCancellation()
        return OnboardingCall(OnboardingStep.FinishRestore(entry), cancellation::cancel) { setup ->
            core.host.resumeReplacement(entry.libraryId, BridgeReplacedBy.RESTORE, setup, cancellation)
        }
    }

    /** Finish the restore onto this device from what core kept. */
    fun resumeRestore(restore: BridgeUnfinishedRestore): OnboardingCall {
        val cancellation = core.calls.newCancellation()
        return OnboardingCall(OnboardingStep.ResumeRestore(restore), cancellation::cancel) { setup ->
            core.host.resumeRestore(restore, setup, cancellation)
        }
    }

    /** Restore from the person's restore code, over this device's copy when [from] says so. */
    fun restore(
        from: OnboardingStep.Restore,
        credentials: BridgeS3Credentials?,
    ): OnboardingCall {
        val cancellation = core.calls.newCancellation()
        return when (val entry = from.entry) {
            is RestoreOver -> {
                val opening = core.calls.newOpenProgress()
                OnboardingCall(from, cancellation::cancel, opening = opening) { setup ->
                    core.host.restoreReplacingDevice(
                        entry.libraryId,
                        from.code,
                        credentials,
                        deviceName(context),
                        setup,
                        opening.opening,
                        cancellation,
                    )
                }
            }

            CodeEntry.NewDevice -> {
                OnboardingCall(from, cancellation::cancel) { setup ->
                    core.host.restoreFromCode(from.code, credentials, deviceName(context), setup, cancellation)
                }
            }
        }
    }

    /** Restore from a code saved on this phone, with the S3 key typed in when it needs one. */
    fun restore(
        from: OnboardingStep.RestoreSaved,
        credentials: BridgeS3Credentials?,
    ): OnboardingCall {
        val cancellation = core.calls.newCancellation()
        return OnboardingCall(from, cancellation::cancel) { setup ->
            core.host.restoreFromSavedCode(from.saved.code, credentials, deviceName(context), setup, cancellation)
        }
    }

    /**
     * Ask the device that shows the pairing code to add this one. Leaving the
     * screen drops the call, which ends the pairing and removes this device's
     * copy.
     */
    fun pair(
        from: OnboardingStep.Pair,
        credentials: BridgeS3Credentials?,
    ): OnboardingCall {
        val control = newJoinControl()
        return OnboardingCall(from, control::cancel, control) { setup ->
            core.host.joinWithPairing(from.code, credentials, deviceName(context), setup, control)
        }
    }

    /**
     * Join from an invite's code, or resume a join under way. Leaving the
     * screen drops the call and keeps the join, which the next launch resumes.
     */
    fun join(from: OnboardingStep.Invite): OnboardingCall {
        val control = newJoinControl()
        return OnboardingCall(from, control::cancel, control) { setup ->
            when (val start = from.start) {
                is JoinStart.Code -> {
                    core.host.joinWithInvite(start.code, start.name, deviceName(context), setup, control)
                }

                is JoinStart.Unfinished -> {
                    core.host.resumeJoin(start.join, setup, control)
                }
            }
        }
    }

    /** [call] runs from now, until [ended] says it answered. */
    fun started(call: OnboardingCall): RunningCall =
        RunningCall(call, core.calls.newSetupStatus()).also { running = it }

    /** Close what [ended] held, which no longer runs. */
    fun ended(ended: RunningCall) {
        ended.close()
        if (running === ended) running = null
    }

    /**
     * Stop the running restore, or a join whose request isn't sent yet. coven
     * removes an installation it had not yet published, and the call ends as
     * cancelled, which returns to the code it started from.
     */
    fun cancel() {
        running?.call?.stop?.invoke()
    }

    /**
     * Whether the running join's waiting screen shows. While it does, the
     * join checks for approval every few seconds.
     */
    fun setWaitingScreenShown(shown: Boolean) {
        waitingScreenShown = shown
        running?.call?.control?.setScreenShown(shown)
    }

    private fun newJoinControl(): BridgeJoinControl {
        val control = core.calls.newControl()
        // A new control checks on coven's doubling waits until told the screen shows.
        if (waitingScreenShown) control.setScreenShown(true)
        return control
    }
}
