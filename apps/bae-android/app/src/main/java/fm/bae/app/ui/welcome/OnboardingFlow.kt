package fm.bae.app.ui.welcome

import android.content.Context
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.session.RestoreFinishing
import fm.bae.app.somethingWentWrong
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeCodeInfo
import uniffi.bae_bridge.BridgeCodeMetadata
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeInviteInfo
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeUnfinishedJoin
import uniffi.bae_bridge.BridgeUnfinishedRestore
import uniffi.bae_bridge.BridgeUnfinishedSetup
import uniffi.bae_bridge.decodeCodeInfo
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOAuthAccess
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeStorageFailure

private const val TAG = "bae.OnboardingFlow"
private val logger = BaeLogger(TAG)

/**
 * What the person enters a code for: a new device, or a restore over this
 * device's copy of a library ([RestoreOver]). On a new device the code decides:
 * the person's own restore code or pairing code adds this device to their
 * library, and an invite joins someone's. A restore over this device's copy
 * takes no invite and no pairing code.
 */
sealed interface CodeEntry {
    /** A new device, on the welcome screen. */
    data object NewDevice : CodeEntry
}

/**
 * Where onboarding stands: a code to scan, type or pick from those saved on
 * this phone, a code read and waiting on the person, or a restore or join
 * running.
 */
sealed interface OnboardingStep {
    /**
     * No code yet: the person scans or types one for [entry]. [unanswered] is the code they gave when the computer
     * that keeps its library did not answer, which they can try again or change.
     */
    data class EnterCode(
        val entry: CodeEntry,
        val unanswered: UnansweredCode? = null,
    ) : OnboardingStep

    /** A [code] whose library is kept on a computer that did not answer, and the [attempt] that asked it. */
    data class UnansweredCode(
        val code: String,
        val attempt: AskedCode,
    )

    /** A step past the code screen for [entry], which Back returns to. */
    sealed interface PastCode {
        val entry: CodeEntry
    }

    /**
     * What a restore or join for [entry] runs from: a code the person scanned
     * or typed, one saved on this phone, or what core kept for a restore that
     * stopped partway.
     */
    sealed interface Attempt : PastCode

    /**
     * A code the person scanned or typed for [entry]: a restore, whose form
     * waits on the person when the code was typed or lacks its S3 key, or an
     * invite, which asks the person's name before it joins.
     */
    sealed interface EnteredCode : Attempt

    /** A code with what its call needs, so the call can ask the computer or cloud that keeps the library. */
    sealed interface AskedCode : EnteredCode

    /**
     * A code of the person's own, read, that adds this device to their library:
     * their restore code or a pairing code. S3 asks for its access key before
     * going on unless the code holds it, as a QR code from the person's own
     * device does.
     */
    sealed interface OwnCode :
        AskedCode,
        OnboardingStep {
        val code: String
        val metadata: BridgeCodeMetadata

        /** Whether going on needs the S3 access key typed in: an S3 code that doesn't hold it. */
        val needsS3Key: Boolean
            get() = metadata.s3Key == BridgeCodeS3Key.TYPED
    }

    /** The person's own restore code, read. */
    data class Restore(
        override val code: String,
        override val metadata: BridgeCodeMetadata,
        override val entry: CodeEntry,
    ) : OwnCode

    /**
     * A pairing code another of the person's devices shows, read. This device
     * asks it to add this one and waits for its approval.
     */
    data class Pair(
        override val code: String,
        override val metadata: BridgeCodeMetadata,
        override val entry: CodeEntry,
    ) : OwnCode

    /**
     * A pairing that ended without letting this device in, whether it was
     * declined, expired or closed on the other device: one step that says so
     * and what to do. OK, and Back, return to the code screen.
     */
    data class PairingEnded(
        override val entry: CodeEntry,
    ) : PastCode,
        OnboardingStep

    /**
     * A restore code coven saved on this phone, chosen in the welcome's list.
     * It restores at once unless its S3 library has no key saved beside it,
     * which the person types in first.
     */
    data class RestoreSaved(
        val saved: SavedRestoreCode,
    ) : Attempt,
        OnboardingStep {
        /** Saved codes are listed on a new device's welcome only. */
        override val entry: CodeEntry
            get() = CodeEntry.NewDevice
    }

    /**
     * A restore over this device's copy that stopped partway, which the app's
     * open finishes from what core kept: no code, no sign-in.
     */
    data class FinishRestore(
        override val entry: RestoreOver,
    ) : Attempt

    /**
     * A restore onto this device that stopped after it recorded itself,
     * finished from what core kept: no code, and a sign-in only when the kept
     * one is gone or refused.
     */
    data class ResumeRestore(
        val restore: BridgeUnfinishedRestore,
    ) : Attempt {
        /** Only a new device's welcome goes on with one. */
        override val entry: CodeEntry
            get() = CodeEntry.NewDevice
    }

    /**
     * An invite's code, read, whose person still has to give their name
     * before joining: the name the join's request carries. Going back
     * returns to the code screen.
     */
    data class JoinName(
        val code: String,
        val invite: BridgeInviteInfo,
        override val entry: CodeEntry,
    ) : EnteredCode,
        OnboardingStep

    /**
     * A join that ended without letting this device in, whether the invite
     * was declined, cancelled or expired, or the device that made it is gone:
     * one step that says so and whom to ask for a new one. OK, and Back,
     * return to the code screen.
     */
    data class JoinEnded(
        val invite: BridgeInviteInfo,
        override val entry: CodeEntry,
    ) : PastCode,
        OnboardingStep

    /**
     * An invite joining, from a name just given, or a join under way that
     * continues with the name its request carries: joining starts at once,
     * with no form, from [start].
     */
    data class Invite(
        val start: JoinStart,
        val invite: BridgeInviteInfo,
        override val entry: CodeEntry,
    ) : AskedCode

    /**
     * A restore with [from], or a join when [from] is an invite, running;
     * [state] is core's latest report of where it stands and whether it can
     * still be cancelled, null until the first arrives, which only what shows
     * it reads, so a new report changes no step; and [steps] the
     * counted step it runs, opening or loading, which its line draws each
     * frame. A restore over this device's copy just opens it when this device
     * holds the code's keys, and [openSteps] are that open's steps; null for
     * any other attempt.
     */
    data class Running(
        val from: Attempt,
        val state: State<BridgeBootstrapState?>,
        val steps: LatestSource<BridgeBootstrapStep>,
        val openSteps: LatestSource<BridgeOpenProgress>? = null,
    ) : OnboardingStep {
        /** Whether core says the call can still be cancelled. Its reader runs only when this changes. */
        val cancellable: State<Boolean> = derivedStateOf { state.value?.cancellable == true }

        /**
         * The wait for approval core reports, null while the call waits for
         * none. Its reader runs only when this changes.
         */
        val approvalWait: State<BridgeBootstrapStatus.WaitingForApproval?> =
            derivedStateOf { state.value?.status as? BridgeBootstrapStatus.WaitingForApproval }

        /**
         * Whether the computer that keeps the library does not answer while the call goes on trying. Its reader
         * runs only when this changes.
         */
        val unanswered: State<Boolean> = derivedStateOf { state.value?.unanswered == true }
    }
}

/**
 * How a code reached onboarding: a scanned code starts as soon as it holds all
 * it needs, since the person scanned it to add this device; a typed restore
 * code shows what it read before the person adds.
 */
enum class CodeSource { SCANNED, TYPED }

/**
 * Where a join starts: an invite's code with the name the person gave, or a
 * join this device has under way, which asks for no name.
 */
sealed interface JoinStart {
    data class Code(
        val code: String,
        val name: String,
    ) : JoinStart

    data class Unfinished(
        val join: BridgeUnfinishedJoin,
    ) : JoinStart
}

/**
 * What a code read for [entry] asks of the person: the person's own restore
 * code restores, and their pairing code asks the device that shows it to add
 * this one; an invite asks their name, then joins the library it names. A
 * restore over this device's copy takes no invite and no pairing code: the
 * code goes to the restore, and core says so.
 */
fun codeReadStep(
    code: String,
    info: BridgeCodeInfo,
    entry: CodeEntry,
): OnboardingStep.EnteredCode =
    when (info) {
        is BridgeCodeInfo.Restore -> {
            OnboardingStep.Restore(code, info.metadata, entry)
        }

        is BridgeCodeInfo.Pairing -> {
            when (entry) {
                is RestoreOver -> {
                    OnboardingStep.Restore(code, info.metadata, entry)
                }

                CodeEntry.NewDevice -> {
                    OnboardingStep.Pair(code, info.metadata, entry)
                }
            }
        }

        is BridgeCodeInfo.Invite -> {
            when (entry) {
                is RestoreOver -> {
                    OnboardingStep.Restore(code, info.invite.metadata, entry)
                }

                CodeEntry.NewDevice -> {
                    OnboardingStep.JoinName(code, info.invite, entry)
                }
            }
        }
    }

/**
 * The core onboarding runs against: the [host] that restores and joins,
 * [decodeCode], which reads what an entered code says,
 * [errorDisplay], which words a failed call as core says to show it,
 * [bugs], which reports a bug whose error onboarding shows itself, and
 * [calls], which makes what each restore or join is handed beside the [host].
 */
class OnboardingCore(
    val host: BridgeHostInterface,
    val errorDisplay: (BridgeException) -> DisplayError?,
    val bugs: BugReports,
    val calls: CallCore,
    val decodeCode: (String) -> BridgeCodeInfo = ::decodeCodeInfo,
)

/**
 * What a restore or join is handed beside the host: [newSetupStatus] makes the setup it says where
 * it stands through, [newCancellation] the stop of a restore, [newOpenProgress] the open a restore
 * over this device's copy reports its steps in, and [newControl] the control a join runs with.
 */
class CallCore(
    val newSetupStatus: () -> LibrarySetupStatus,
    val newCancellation: () -> BridgeCancellation,
    val newOpenProgress: () -> LibraryOpenProgress,
    val newControl: () -> BridgeJoinControl = ::BridgeJoinControl,
)

/** Why the flow looks for a call under way to go on with. */
private sealed interface Look {
    /** What core has under way for this look, null when nothing is. */
    suspend fun underWay(host: BridgeHostInterface): BridgeUnfinishedSetup?

    /** The welcome opens, or lists again after a discard. */
    data object Opening : Look {
        override suspend fun underWay(host: BridgeHostInterface) = host.unfinishedSetup(null)
    }

    /** The attempt from [from] answered that a call is under way. */
    sealed interface Answered : Look {
        val from: OnboardingStep.Attempt

        /** The bug when core lists no call to go on with. */
        val nothingListed: String
    }

    /** A cancel came as the join's request was sent, which leaves a join of the invite's library. */
    data class SentRequest(
        override val from: OnboardingStep.Invite,
    ) : Answered {
        override val nothingListed = "The sent request left no unfinished join"

        override suspend fun underWay(host: BridgeHostInterface) =
            host.unfinishedJoinFor(from.invite.metadata.libraryId)?.let { BridgeUnfinishedSetup.Join(it) }
    }

    /** Another join or restore of [libraryId] kept the attempt from starting. */
    data class CallUnderWay(
        override val from: OnboardingStep.Attempt,
        val libraryId: String,
    ) : Answered {
        override val nothingListed = "The call under way is no unfinished join or restore"

        override suspend fun underWay(host: BridgeHostInterface) = host.unfinishedSetup(libraryId)
    }
}

/**
 * Onboarding's one flow: a code, scanned or typed, is either the person's own
 * restore code or an invite, and this device restores or joins with it; a
 * restore code saved on this phone restores from the welcome's list. With
 * [restoreOver], the code restores over this device's copy of that library. What either produced goes to
 * [onBootstrapped]; an invite that ended without letting this device in returns
 * to the code screen with that said.
 */
class OnboardingFlow(
    private val scope: CoroutineScope,
    private val context: Context,
    private val core: OnboardingCore,
    private val oauthProvidersError: String?,
    restoreOver: RestoreOver?,
    private val onBootstrapped: (BridgeBootstrapResult) -> Unit,
) {
    var step by mutableStateOf<OnboardingStep>(OnboardingStep.EnterCode(restoreOver ?: CodeEntry.NewDevice))
        private set
    var error by mutableStateOf<DisplayError?>(null)

    /** The unfinished join or restore this phone can't read, which listing what is under way failed on. */
    val unreadable =
        UnreadableInstallation(
            scope,
            core.host,
            onFailed = { error = core.errorDisplay(it) },
            listAgain = {
                error = null
                resumeUnfinished(Look.Opening)
            },
        )

    /**
     * The restore codes saved on this phone, which the welcome lists; null for
     * a restore over this device's copy, which takes the person's current code.
     */
    val savedCodes: SavedRestoreCodes? =
        if (restoreOver == null) SavedRestoreCodes(scope, core.host, core.errorDisplay) else null

    private val calls = OnboardingCalls(context, core)

    /** The open that finishes the restore this flow shows; null when none does. */
    private val finishing = (restoreOver?.finishing as? RestoreFinishing.Running)?.loading

    init {
        when (val finishing = restoreOver?.finishing) {
            is RestoreFinishing.Running -> {
                val from = OnboardingStep.FinishRestore(restoreOver)
                step = OnboardingStep.Running(from, finishing.loading.finishing, finishing.loading.finishingSteps)
            }

            is RestoreFinishing.Stopped -> {
                error = core.errorDisplay(finishing.error)
            }

            // A join this device had under way when bae stopped opens on its
            // waiting screen and goes on checking; with none, a restore that
            // stopped partway goes on finishing.
            null -> {
                if (restoreOver == null) resumeUnfinished(Look.Opening)
            }
        }
    }

    /**
     * Go on with what this device has under way, one at a time: the setup core
     * answers, or after a sent request the join of the invite's library. As the
     * welcome opens there may be nothing; after an attempt's answer that a call
     * is under way, nothing is a bug.
     */
    private fun resumeUnfinished(look: Look) {
        scope.launch {
            try {
                goOn(look.underWay(core.host), look)
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                lookFailed(look, e)
            }
        }
    }

    /** Go on with [found], what [look] found under way. */
    private fun goOn(
        found: BridgeUnfinishedSetup?,
        look: Look,
    ) {
        when (found) {
            is BridgeUnfinishedSetup.Join -> {
                val join = found.join
                val invite = OnboardingStep.Invite(JoinStart.Unfinished(join), join.info(), CodeEntry.NewDevice)
                run(calls.join(invite))
            }

            is BridgeUnfinishedSetup.Restore -> {
                run(calls.resumeRestore(found.restore))
            }

            null -> {
                if (look is Look.Answered) showBroken(look.from, look.nothingListed)
            }
        }
    }

    /** Say why [look] failed, on the attempt's form or on the welcome. */
    private fun lookFailed(
        look: Look,
        e: BridgeException,
    ) {
        logger.error("looking for what is under way failed", e)
        // The answer left the running step, which no work is behind now.
        if (look is Look.Answered) step = look.from.formStep()
        val category = (e as? BridgeException.Diagnostic)?.category
        if (category is BridgeErrorCategory.UnfinishedInstallationUnreadable) {
            unreadable.found(category.libraryId)
        }
        // The welcome's row says which installation can't be read; a form shows no row.
        if (category !is BridgeErrorCategory.UnfinishedInstallationUnreadable || look is Look.Answered) {
            error = core.errorDisplay(e)
        }
    }

    /** Report the bug [message] that the attempt from [from] met, and say on its form that something went wrong. */
    private fun showBroken(
        from: OnboardingStep.Attempt,
        message: String,
    ) {
        core.bugs.reportShownInPlace("set up a library", IllegalStateException(message))
        step = from.formStep()
        error = context.somethingWentWrong()
    }

    /**
     * Read [text], scanned or typed on [from] as [source] says, and move to
     * what its code asks of the person. A code from the person's own device
     * holds their S3 key.
     */
    fun enter(
        from: OnboardingStep.EnterCode,
        text: String,
        source: CodeSource,
    ) {
        leaveUnanswered(from)
        val code = text.trim()
        val info =
            try {
                core.decodeCode(code)
            } catch (e: BridgeException) {
                logger.warning("the entered code can't be used", e)
                // A code for a provider this build lacks says so; any other is no code at all.
                val category = (e as? BridgeException.Diagnostic)?.category
                error =
                    if (category == BridgeErrorCategory.Storage(BridgeStorageFailure.ProviderUnavailable)) {
                        core.errorDisplay(e)
                    } else {
                        DisplayError(context.getString(R.string.onboarding_code_invalid))
                    }
                return
            }
        advance(from, code, info, source)
    }

    /** Move from [from] to what [code], which decodes to [info], asks of the person. */
    fun advance(
        from: OnboardingStep.EnterCode,
        code: String,
        info: BridgeCodeInfo,
        source: CodeSource,
    ) {
        val metadata =
            when (info) {
                is BridgeCodeInfo.Restore -> info.metadata
                is BridgeCodeInfo.Pairing -> info.metadata
                is BridgeCodeInfo.Invite -> info.invite.metadata
            }
        if (signInUnavailable(metadata.oauthAccess)) return
        error = null
        when (val read = codeReadStep(code, info, from.entry)) {
            // An invite goes on with a join under way for its library, which
            // asks no name (coven refuses a second, different one), or else
            // asks the person's name.
            is OnboardingStep.JoinName -> {
                goOnOrAskName(read)
            }

            is OnboardingStep.Invite -> {
                run(calls.join(read))
            }

            is OnboardingStep.OwnCode -> {
                if (source == CodeSource.SCANNED && !read.needsS3Key) add(read, credentials = null) else step = read
            }
        }
    }

    /** Continue the join under way for [read]'s library, or else ask the person's name. */
    private fun goOnOrAskName(read: OnboardingStep.JoinName) {
        scope.launch {
            try {
                val library = read.invite.metadata.libraryId
                val underWay = core.host.unfinishedJoinFor(library)
                if (underWay == null) {
                    step = read
                } else {
                    run(calls.join(OnboardingStep.Invite(JoinStart.Unfinished(underWay), read.invite, read.entry)))
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                logger.error("listing the joins under way failed", e)
                error = core.errorDisplay(e)
            }
        }
    }

    /** Join as the person who typed [name] on [from]'s step, which the join's request carries. */
    fun join(
        from: OnboardingStep.JoinName,
        name: String,
    ) {
        run(calls.join(OnboardingStep.Invite(JoinStart.Code(from.code, name.trim()), from.invite, from.entry)))
    }

    /**
     * Restore from [saved], chosen in the welcome's list: at once when it holds
     * all it needs, as a scanned code does; an S3 library with no key saved
     * beside the code asks for the key first.
     */
    fun openSaved(saved: SavedRestoreCode) {
        if (signInUnavailable(saved.info.oauthAccess)) return
        error = null
        val read = OnboardingStep.RestoreSaved(saved)
        if (saved.needsS3Key) step = read else restore(read, credentials = null)
    }

    /**
     * Whether a restore or join needing [oauthAccess] can't start: a provider
     * that needs a sign-in can't be reached when the app's registrations
     * failed to load, which [error] then says, rather than starting.
     */
    private fun signInUnavailable(oauthAccess: BridgeOAuthAccess?): Boolean {
        if (oauthAccess == null || oauthProvidersError == null) return false
        error = DisplayError(context.coreString("ui.load_error.sign_in_settings.line"), oauthProvidersError)
        return true
    }

    /** Run the attempt again that the computer keeping the library did not answer. */
    fun tryAgain(unanswered: OnboardingStep.UnansweredCode) {
        when (val attempt = unanswered.attempt) {
            // A library that a computer keeps has no S3 key.
            is OnboardingStep.OwnCode -> add(attempt, credentials = null)

            is OnboardingStep.Invite -> run(calls.join(attempt))
        }
    }

    /** Forget the code on [from] that got no answer. */
    fun leaveUnanswered(from: OnboardingStep.EnterCode) {
        if (from.unanswered != null) step = from.copy(unanswered = null)
    }

    /** Back to the code screen from a step past it. */
    fun back(from: OnboardingStep.PastCode) {
        error = null
        step = OnboardingStep.EnterCode(from.entry)
    }

    /**
     * Add this device with [from], the person's restore code, or their pairing
     * code, which asks the device that shows it to add this one.
     */
    fun add(
        from: OnboardingStep.OwnCode,
        credentials: BridgeS3Credentials?,
    ) {
        when (from) {
            is OnboardingStep.Restore -> {
                run(calls.restore(from, credentials))
            }

            is OnboardingStep.Pair -> {
                run(calls.pair(from, credentials))
            }
        }
    }

    /** Restore from a code saved on this phone, with the S3 key typed in when it needs one. */
    fun restore(
        from: OnboardingStep.RestoreSaved,
        credentials: BridgeS3Credentials?,
    ) {
        run(calls.restore(from, credentials))
    }

    /** Whether the running join's waiting screen shows, which [OnboardingCalls] holds the join to. */
    fun setWaitingScreenShown(shown: Boolean) {
        calls.setWaitingScreenShown(shown)
    }

    /** Stop the running restore or join, as [OnboardingCalls.cancel] says, or the app's open that finishes one. */
    fun cancel() {
        if (finishing == null) calls.cancel() else finishing.cancellation.cancel()
    }

    /** Run [call], and move to what its answer asks for. */
    private fun run(call: OnboardingCall) {
        error = null
        val running = calls.started(call)
        step = OnboardingStep.Running(call.from, running.state, steps = running.steps, openSteps = running.openSteps)
        // Started even when the scope is already cancelled, so the setup made
        // above is closed by the `finally` below.
        scope.launch(start = CoroutineStart.ATOMIC) {
            try {
                answered(call.from, running.answer())
            } catch (e: BridgeException.Cancelled) {
                logger.debug("onboarding cancelled by the person", e)
                step = call.from.formStep()
            } catch (e: BridgeException) {
                logger.error("restoring or joining failed", e)
                val unanswered = if (e.computerNotReached()) call.from.unansweredCode() else null
                if (unanswered == null) {
                    step = call.from.formStep()
                    error = core.errorDisplay(e)
                } else {
                    step = OnboardingStep.EnterCode(call.from.entry, unanswered)
                }
            } finally {
                calls.ended(running)
            }
        }
    }

    /** Move to what core's answer [result] to the attempt from [from] asks for. */
    private fun answered(
        from: OnboardingStep.Attempt,
        result: BridgeBootstrapResult,
    ) {
        when (result) {
            BridgeBootstrapResult.Declined -> {
                step =
                    when (from) {
                        is OnboardingStep.Invite -> OnboardingStep.JoinEnded(from.invite, from.entry)
                        is OnboardingStep.Pair -> OnboardingStep.PairingEnded(from.entry)
                        else -> error("only a join or a pairing ends without letting it in")
                    }
            }

            // The cancel came as the request was sent: the join goes on.
            BridgeBootstrapResult.JoinRequestSent -> {
                if (from is OnboardingStep.Invite) {
                    resumeUnfinished(Look.SentRequest(from))
                } else {
                    showBroken(from, "Only an invite's join sends a join request")
                }
            }

            // Another join or restore of this library is under way on this device; it goes on instead.
            is BridgeBootstrapResult.CallUnderWay -> {
                resumeUnfinished(Look.CallUnderWay(from, result.libraryId))
            }

            // Deleted since the welcome listed it; the welcome reads the list
            // again, without it.
            BridgeBootstrapResult.SavedCodeRemoved -> {
                step = OnboardingStep.EnterCode(from.entry)
                error = DisplayError(context.getString(R.string.onboarding_saved_code_removed))
            }

            else -> {
                onBootstrapped(result)
            }
        }
    }
}

/**
 * Where an ended restore or join returns: a restore's form, or the code
 * screen for an invite or the finishing of a restore that stopped partway,
 * which have none.
 */
private fun OnboardingStep.Attempt.formStep(): OnboardingStep =
    when (this) {
        is OnboardingStep.Restore -> {
            this
        }

        is OnboardingStep.Pair -> {
            this
        }

        is OnboardingStep.RestoreSaved -> {
            this
        }

        // A join refused after the person gave their name, such as a name core
        // refuses, returns to the name step, with its error.
        is OnboardingStep.Invite -> {
            when (val start = start) {
                is JoinStart.Code -> OnboardingStep.JoinName(start.code, invite, entry)
                is JoinStart.Unfinished -> OnboardingStep.EnterCode(entry)
            }
        }

        is OnboardingStep.JoinName -> {
            OnboardingStep.EnterCode(entry)
        }

        is OnboardingStep.FinishRestore -> {
            OnboardingStep.EnterCode(entry)
        }

        is OnboardingStep.ResumeRestore -> {
            OnboardingStep.EnterCode(entry)
        }
    }

/** Whether a call failed because the computer that keeps the library did not answer. */
private fun BridgeException.computerNotReached(): Boolean =
    (this as? BridgeException.Diagnostic)?.category ==
        BridgeErrorCategory.Storage(BridgeStorageFailure.ComputerNotReached)

/** The entered code this attempt runs from, to try again; null for an attempt with no code to show. */
private fun OnboardingStep.Attempt.unansweredCode(): OnboardingStep.UnansweredCode? =
    when (this) {
        is OnboardingStep.OwnCode -> {
            OnboardingStep.UnansweredCode(code, attempt = this)
        }

        is OnboardingStep.Invite -> {
            when (val start = start) {
                is JoinStart.Code -> OnboardingStep.UnansweredCode(start.code, attempt = this)
                is JoinStart.Unfinished -> null
            }
        }

        is OnboardingStep.JoinName, is OnboardingStep.RestoreSaved, is OnboardingStep.FinishRestore,
        is OnboardingStep.ResumeRestore,
        -> {
            null
        }
    }
