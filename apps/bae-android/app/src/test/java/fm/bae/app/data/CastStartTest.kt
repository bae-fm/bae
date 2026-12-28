package fm.bae.app.data

import android.app.Application
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.withContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeAirPlayCode
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAnswer
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAsked
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRefused
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeRendererKind
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class CastStartTest {
    private val scope = TestScope(UnconfinedTestDispatcher())
    private val kitchen =
        BridgeCastReceiver(
            id = "kitchen",
            name = "Kitchen",
            kind = BridgeRendererKind.AIR_PLAY,
            model = null,
            address = "192.168.1.40",
            takesVolume = true,
        )
    private val den =
        BridgeCastReceiver(
            id = "den",
            name = "Den",
            kind = BridgeRendererKind.DLNA,
            model = null,
            address = "192.168.1.40",
            takesVolume = true,
        )
    private val told = mutableListOf<DisplayError>()

    private fun failingStart(pickerOpen: Boolean) =
        CastStart(
            scope = scope,
            castTo = { _, _ -> throw BridgeException.Diagnostic(BridgeErrorCategory.Network, "unreachable") },
            failureOf = { DisplayError("Couldn't reach it", null) },
            pickerOpen = { pickerOpen },
            tell = { told += it },
        )

    @Test
    fun aCastThatFailsWhileThePickerIsOpenShowsWhyInThePickerAndStopsConnecting() {
        val start = failingStart(pickerOpen = true)

        start.cast(kitchen)

        val failure = start.failure.value!!
        assertNull(start.connecting.value)
        assertEquals("Couldn't reach it", failure.line)
        assertNull(failure.refusingReceiver)
        assertEquals(emptyList<DisplayError>(), told)
        assertNull(start.started.value)
    }

    @Test
    fun aCastThatFailsAfterThePickerClosedIsToldNotHeld() {
        val start = failingStart(pickerOpen = false)

        start.cast(kitchen)

        assertNull(start.connecting.value)
        assertNull(start.failure.value)
        assertEquals(listOf("Couldn't reach it"), told.map { it.line })
    }

    @Test
    fun theFailureThePickerShowedGoesWhenItCloses() {
        val start = failingStart(pickerOpen = true)
        start.cast(kitchen)

        start.clearFailure()

        assertNull(start.failure.value)
    }

    @Test
    fun aNewerCastCallsOffTheOneStillConnecting() {
        val waiting = CompletableDeferred<Unit>()
        val reached = mutableListOf<String>()
        val start =
            CastStart(
                scope = scope,
                castTo = { id, _ ->
                    if (id == "kitchen") waiting.await()
                    reached += id
                },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        val kitchenAsked = start.cast(kitchen)
        assertEquals(
            "Kitchen",
            start.connecting.value
                ?.receiver
                ?.name,
        )
        val denAsked = start.cast(den)
        waiting.complete(Unit)

        assertEquals(listOf("den"), reached)
        assertTrue(start.didStart(denAsked))
        assertFalse(start.didStart(kitchenAsked))
        assertNull(start.connecting.value)
    }

    @Test
    fun aLaterCastEndsTheEarlierStart() {
        val answers = Channel<Unit>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, _ -> answers.receive() },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        val kitchenAsked = start.cast(kitchen)
        answers.trySend(Unit)
        assertTrue(start.didStart(kitchenAsked))

        val denAsked = start.cast(den)
        assertEquals(den, start.connecting.value?.receiver)
        assertNull(start.started.value)
        assertFalse(start.didStart(kitchenAsked))
        assertFalse(start.didStart(denAsked))

        answers.trySend(Unit)
        assertTrue(start.didStart(denAsked))
        assertFalse(start.didStart(kitchenAsked))
    }

    @Test
    fun aCastWhoseCallIsCancelledStopsConnecting() {
        val call = CompletableDeferred<Unit>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, _ -> call.await() },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        val asked = start.cast(kitchen)
        call.cancel()

        assertNull(start.connecting.value)
        assertNull(start.failure.value)
        assertFalse(start.didStart(asked))
        assertEquals(emptyList<DisplayError>(), told)
    }

    @Test
    fun aCastThatConnectsClosesOnlyThePlaceThatAskedForIt() {
        val waiting = CompletableDeferred<Unit>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, _ -> waiting.await() },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        // A picker asks, is closed, and a second opens before the connect finishes: the second asked nothing.
        val firstPickerAsked = start.cast(kitchen)
        val secondPickerAsked: CastStart.Attempt? = null
        assertFalse(start.didStart(firstPickerAsked))
        waiting.complete(Unit)

        assertTrue(start.didStart(firstPickerAsked))
        assertFalse(start.didStart(secondPickerAsked))
    }

    /** Core says the receiver holds the cast for its owner and then that it answered, and the cast follows. */
    @Test
    fun aReceiverHoldingTheCastForItsOwnerIsMarkedUntilItAnswers() {
        val answered = CompletableDeferred<Unit>()
        val connected = CompletableDeferred<Unit>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, prompt ->
                    prompt.ownerDeciding(true)
                    answered.await()
                    prompt.ownerDeciding(false)
                    connected.await()
                },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        start.cast(kitchen)
        assertEquals(CastStart.Connecting(kitchen, ownerDeciding = true), start.connecting.value)
        answered.complete(Unit)
        assertEquals(CastStart.Connecting(kitchen, ownerDeciding = false), start.connecting.value)
        connected.complete(Unit)

        assertNull(start.connecting.value)
    }

    private val pinRequest =
        BridgeAirPlayCodeRequest(
            code = BridgeAirPlayCode.PIN,
            why = BridgeAirPlayCodeAsked.FIRST_PAIRING,
            lastTry = null,
        )

    @Test
    fun aReceiversAskOpensTheDialogAndPairHandsBackTheCode() {
        val entered = mutableListOf<BridgeAirPlayCodeAnswer>()
        val wrong = pinRequest.copy(lastTry = BridgeAirPlayCodeRefused.WRONG_CODE)
        val finish = CompletableDeferred<Unit>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, prompt ->
                    entered += prompt.code(pinRequest)
                    entered += prompt.code(wrong)
                    finish.await()
                },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        start.cast(kitchen)
        assertEquals(pinRequest, start.codeSheet.value?.request)
        assertFalse(start.codeSheet.value!!.pairing)

        start.pair("0482")
        assertEquals(wrong, start.codeSheet.value?.request)
        assertFalse(start.codeSheet.value!!.pairing)
        start.pair("1234")
        assertTrue(start.codeSheet.value!!.pairing)
        assertEquals(listOf(BridgeAirPlayCodeAnswer.Entered("0482"), BridgeAirPlayCodeAnswer.Entered("1234")), entered)

        finish.complete(Unit)
        assertNull(start.codeSheet.value)
        assertNull(start.connecting.value)
    }

    @Test
    fun cancelClosesTheDialogAndCallsTheCastOff() {
        val answer = CompletableDeferred<BridgeAirPlayCodeAnswer>()
        val start =
            CastStart(
                scope = scope,
                castTo = { _, prompt ->
                    withContext(NonCancellable) { answer.complete(prompt.code(pinRequest)) }
                },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        val asked = start.cast(kitchen)
        start.cancelCode()

        assertEquals(BridgeAirPlayCodeAnswer.Cancelled, answer.getCompleted())
        assertNull(start.codeSheet.value)
        assertNull(start.connecting.value)
        assertFalse(start.didStart(asked))
    }

    @Test
    fun aCastThatThrowsStopsConnectingAndClosesItsDialog() {
        val thrown = mutableListOf<String?>()
        val start =
            CastStart(
                scope =
                    CoroutineScope(
                        SupervisorJob() + UnconfinedTestDispatcher() +
                            CoroutineExceptionHandler { _, e -> thrown += e.message },
                    ),
                castTo = { _, prompt ->
                    prompt.code(pinRequest)
                    error("core broke")
                },
                failureOf = { null },
                pickerOpen = { true },
                tell = { told += it },
            )

        start.cast(kitchen)
        start.pair("0482")

        assertEquals(listOf("core broke"), thrown)
        assertNull(start.codeSheet.value)
        assertNull(start.connecting.value)
    }

    @Test
    fun aReceiversRefusalKeepsTheReceiverForThePickersTitle() {
        val start =
            CastStart(
                scope = scope,
                castTo = { _, _ ->
                    throw BridgeException.Diagnostic(BridgeErrorCategory.AirPlayLockedOut("Kitchen"), "locked")
                },
                failureOf = {
                    DisplayError(
                        "Kitchen refuses more PIN attempts.",
                        detail = null,
                        offersRetry = false,
                        refusingReceiver = "Kitchen",
                    )
                },
                pickerOpen = { true },
                tell = { told += it },
            )

        start.cast(kitchen)

        assertEquals("Kitchen", start.failure.value?.refusingReceiver)
    }
}
