package fm.bae.app.data

import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.SendChannel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge_playback.AirPlayCodePromptCallback
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAnswer
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.CastStart")

/**
 * The cast the person started last, while it connects. There is one for the open library, not one per
 * place that lists receivers: the picker and the Playback settings show the same start, and closing the one
 * that began it leaves it connecting. A newer start calls off the one before it, and replaces what the app
 * shows of it, also once it has connected. A start that connects shows as [started]; a place that began one
 * closes itself when [didStart] says it is the [Attempt] it was given, so a place opened later never closes
 * for a start it did not ask for.
 *
 * A start that fails says why where the person is: in the picker, which is a sheet that hides a snackbar,
 * while it is open ([failure]); otherwise through [tell]. [failureOf] words a failure and names the
 * receiver that refused it, and is null for one core gives no line, such as a start called off by
 * stopping casting, turning it off, or another cast.
 *
 * An AirPlay 2 receiver that holds the cast while its owner decides whether to accept bae marks [connecting]
 * as [Connecting.ownerDeciding], which the places that list the receiver say on its row.
 *
 * An AirPlay receiver that wants a PIN or a password asks the person through [codeSheet], which the app
 * shows as a dialog over whatever is on screen while it is set: the person's code goes back with [pair],
 * and [cancelCode] calls the cast off.
 */
class CastStart(
    private val scope: CoroutineScope,
    private val castTo: suspend (String, AirPlayCodePromptCallback) -> Unit,
    private val failureOf: (BridgeException) -> DisplayError?,
    private val pickerOpen: () -> Boolean,
    private val tell: (DisplayError) -> Unit,
) {
    /** Views read the values computed from this, each as a flow of its own, which [move] sets. */
    private var last: LastCast = LastCast.Idle
    private var attempts = 0
    private var job: Job? = null

    private val _connecting = MutableStateFlow<Connecting?>(null)

    /** The cast connecting, while one is. */
    val connecting: StateFlow<Connecting?> = _connecting.asStateFlow()

    private val _started = MutableStateFlow<Attempt?>(null)

    /** The latest start, once it has reached playback on its receiver. */
    val started: StateFlow<Attempt?> = _started.asStateFlow()

    private val _failure = MutableStateFlow<DisplayError?>(null)

    /** Why the last start failed, as the picker shows it until it closes or the person casts again. */
    val failure: StateFlow<DisplayError?> = _failure.asStateFlow()

    private val _codeSheet = MutableStateFlow<CodeSheet?>(null)

    /** The dialog that asks for the code the receiver of the cast connecting wants, while it is open. */
    val codeSheet: StateFlow<CodeSheet?> = _codeSheet.asStateFlow()

    /**
     * A cast while it connects: its receiver, and whether the receiver holds it while its owner decides whether to
     * accept bae, which core says once the receiver has held bae's request for five seconds, and again once it
     * answers.
     */
    data class Connecting(
        val receiver: BridgeCastReceiver,
        val ownerDeciding: Boolean,
    )

    /**
     * What the open dialog asks: the receiver, core's request, and whether the person's code is out, so the
     * dialog shows Pairing… until core asks again or the cast ends. [attempt] is the cast whose dialog this is,
     * which keeps one dialog open across its requests.
     */
    @ConsistentCopyVisibility
    data class CodeSheet internal constructor(
        val attempt: Attempt,
        val receiver: BridgeCastReceiver,
        val request: BridgeAirPlayCodeRequest,
        val pairing: Boolean,
    )

    /** One call to [cast]. [started] equals it once that start connects. */
    class Attempt internal constructor(
        private val number: Int,
    ) {
        override fun equals(other: Any?) = other is Attempt && other.number == number

        override fun hashCode() = number
    }

    /**
     * Whether [attempt], what a place was given when it asked, is the start that connected. A place that
     * asked nothing, or asked an earlier start that a later one replaced, gets false.
     */
    fun didStart(attempt: Attempt?): Boolean = attempt != null && attempt == started.value

    /**
     * Switch playback to [receiver], calling off the start an earlier call began. Returns the attempt
     * [started] becomes once playback is on it.
     */
    fun cast(receiver: BridgeCastReceiver): Attempt {
        job?.cancel()
        val attempt = Attempt(++attempts)
        move(LastCast.Casting(attempt, Connecting(receiver, ownerDeciding = false), code = null))
        // Core holds the prompt for the whole cast, so the prompt holds only the sending end of the channel this
        // start reads its requests from. The channel cancels requests the start never shows.
        val asks =
            Channel<CodeAsk>(Channel.UNLIMITED) { request ->
                (request as? CodeAsk.Ask)?.answer?.complete(BridgeAirPlayCodeAnswer.Cancelled)
            }
        val showing = scope.launch { for (ask in asks) take(ask, attempt) }
        job =
            scope.launch {
                try {
                    castTo(receiver.id, CodePrompt(asks))
                    end(attempt) { LastCast.Started(attempt) }
                } catch (e: BridgeException) {
                    end(attempt) { afterFailure(receiver, e) }
                } finally {
                    // A call that was cancelled, or that threw what core never words, ends the cast too.
                    end(attempt) { LastCast.Idle }
                    asks.cancel()
                    showing.cancel()
                }
            }
        return attempt
    }

    /** Hand core the code the person entered in the open dialog, which shows Pairing… until core asks again. */
    fun pair(code: String) {
        val casting = last as? LastCast.Casting ?: return
        casting.code?.let { asked ->
            asked.answer?.let { answer ->
                move(casting.copy(code = asked.copy(answer = null)))
                answer.complete(BridgeAirPlayCodeAnswer.Entered(code))
            }
        }
    }

    /** The person cancelled the open dialog: close it and call off the cast it asks for, which casts nothing. */
    fun cancelCode() {
        if ((last as? LastCast.Casting)?.code == null) return
        job?.cancel()
        move(LastCast.Idle)
    }

    /** The picker closed: what it showed of a failure goes with it. */
    fun clearFailure() {
        if (last is LastCast.Failed) move(LastCast.Idle)
    }

    /** Replace the last cast's state with [next]. Leaving a cast cancels a request of its dialog still open. */
    private fun move(next: LastCast) {
        val left = last as? LastCast.Casting
        last = next
        _connecting.value = next.connecting
        _started.value = next.started
        _failure.value = next.failure
        _codeSheet.value = next.codeSheet
        if (left != null && left.attempt != (next as? LastCast.Casting)?.attempt) left.cancelRequest()
    }

    /** Show what the prompt of the cast [attempt] sent. */
    private fun take(
        ask: CodeAsk,
        attempt: Attempt,
    ) {
        val casting = (last as? LastCast.Casting)?.takeIf { it.attempt == attempt }
        if (casting == null) {
            // A cast that was called off asks and tells nothing more.
            (ask as? CodeAsk.Ask)?.answer?.complete(BridgeAirPlayCodeAnswer.Cancelled)
            return
        }
        when (ask) {
            is CodeAsk.Ask -> {
                casting.cancelRequest()
                move(casting.copy(code = Code(ask.request, ask.answer)))
            }

            is CodeAsk.OwnerDeciding -> {
                move(casting.copy(connecting = casting.connecting.copy(ownerDeciding = ask.deciding)))
            }

            CodeAsk.Withdrawn -> {
                casting.cancelRequest()
                move(casting.copy(code = null))
            }
        }
    }

    /** Show how the cast [attempt] ended, while it is the one connecting; an ended or replaced one shows nothing. */
    private fun end(
        attempt: Attempt,
        next: () -> LastCast,
    ) {
        if ((last as? LastCast.Casting)?.attempt == attempt) move(next())
    }

    /** Where the cast to [receiver] that failed with [e] leaves the last cast, telling the person if no picker will. */
    private fun afterFailure(
        receiver: BridgeCastReceiver,
        e: BridgeException,
    ): LastCast {
        if (e is BridgeException.Cancelled) {
            logger.debug("Cancelled cast to ${receiver.id}", e)
            return LastCast.Idle
        }
        logger.error("Failed to cast to ${receiver.id}", e)
        val failure = failureOf(e)
        return when {
            failure == null -> {
                LastCast.Idle
            }

            pickerOpen() -> {
                LastCast.Failed(failure)
            }

            else -> {
                tell(failure)
                LastCast.Idle
            }
        }
    }

    /** Where the cast the person started last is, and what that shows the views. */
    private sealed interface LastCast {
        val connecting: Connecting? get() = null
        val started: Attempt? get() = null
        val failure: DisplayError? get() = null
        val codeSheet: CodeSheet? get() = null

        /**
         * There is none to show: the person started none, or the last one was called off, threw, failed with an
         * error that went to [tell] or that core gives no line, or had its failure cleared.
         */
        data object Idle : LastCast

        /** The cast connecting: its attempt, what the places that list receivers show of it, and its open dialog. */
        data class Casting(
            val attempt: Attempt,
            override val connecting: Connecting,
            val code: Code?,
        ) : LastCast {
            override val codeSheet: CodeSheet?
                get() = code?.let { CodeSheet(attempt, connecting.receiver, it.request, pairing = it.answer == null) }

            /** Cancel the request of the open dialog, if its answer is still awaited. */
            fun cancelRequest() {
                code?.answer?.complete(BridgeAirPlayCodeAnswer.Cancelled)
            }
        }

        data class Started(
            override val started: Attempt,
        ) : LastCast

        data class Failed(
            override val failure: DisplayError,
        ) : LastCast
    }

    /** What the open dialog asks, and what takes the person's answer to core until their code is out. */
    private data class Code(
        val request: BridgeAirPlayCodeRequest,
        val answer: CompletableDeferred<BridgeAirPlayCodeAnswer>?,
    )
}

/** What a cast's prompt sends its start: a request to show, with what takes the person's code back to core, whether
 *  the receiver holds the cast for its owner, or word that core stopped waiting. */
private sealed interface CodeAsk {
    class Ask(
        val request: BridgeAirPlayCodeRequest,
        val answer: CompletableDeferred<BridgeAirPlayCodeAnswer>,
    ) : CodeAsk

    class OwnerDeciding(
        val deciding: Boolean,
    ) : CodeAsk

    data object Withdrawn : CodeAsk
}

/** The prompt one cast asks for its receiver's code through: the sending end of the channel its start shows each
 *  request from. */
private class CodePrompt(
    private val asks: SendChannel<CodeAsk>,
) : AirPlayCodePromptCallback {
    override suspend fun code(request: BridgeAirPlayCodeRequest): BridgeAirPlayCodeAnswer {
        val answer = CompletableDeferred<BridgeAirPlayCodeAnswer>()
        // A start that stopped reading asks nothing more.
        if (asks.trySend(CodeAsk.Ask(request, answer)).isFailure) return BridgeAirPlayCodeAnswer.Cancelled
        try {
            return answer.await()
        } finally {
            if (!answer.isCompleted) asks.trySend(CodeAsk.Withdrawn)
        }
    }

    override suspend fun ownerDeciding(deciding: Boolean) {
        asks.trySend(CodeAsk.OwnerDeciding(deciding))
    }
}
