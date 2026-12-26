package fm.bae.app.ui.playback

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.R
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.SidePausePrompt
import fm.bae.app.playback.libraryDisplay
import fm.bae.app.ui.LocalNowMs
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.work.WorkCounter
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.bae_bridge_shared.BridgeCountdown
import java.time.Instant

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidSidePauseTest {
    @get:Rule
    val compose = createComposeRule()

    private val context = RuntimeEnvironment.getApplication()
    private val checkboxLabel = "Pause between sides"
    private val close = context.getString(R.string.close)
    private val play = context.getString(R.string.play)

    private class Answers {
        var turnedOff = 0
        var played = 0
        var closed = 0
    }

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    private fun show(
        prompt: SidePausePrompt = PreviewData.sidePausePrompt(),
        nowMs: () -> Long = { 0L },
    ): Answers {
        val answers = Answers()
        // The countdown line ticks with a coroutine delay; a clock that only
        // moves when asked keeps the rule from chasing it forever.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalNowMs provides nowMs) {
                    AndroidSidePause(
                        track =
                            NowPlaying(
                                trackId = "trk-1",
                                display = libraryDisplay(),
                                sidePausePrompt = prompt,
                            ),
                        onTurnOffPauseBetweenSides = { answers.turnedOff++ },
                        onPlay = { answers.played++ },
                        onClose = { answers.closed++ },
                    )
                }
            }
        }
        compose.mainClock.advanceTimeByFrame()
        return answers
    }

    @Test
    fun closingWithTheBoxCheckedOnlyStopsTheCountdown() {
        val answers = show()

        compose.onNodeWithText(checkboxLabel).assertIsOn()
        compose.onNodeWithText(close).performClick()
        compose.mainClock.advanceTimeByFrame()

        assertEquals(0, answers.turnedOff)
        assertEquals(1, answers.closed)
        assertEquals(0, answers.played)
        compose.onNodeWithText(close).assertDoesNotExist()
    }

    @Test
    fun closingWithTheBoxUncheckedTurnsTheSettingOff() {
        val answers = show()

        compose.onNodeWithText(checkboxLabel).performClick()
        compose.onNodeWithText(close).performClick()
        compose.mainClock.advanceTimeByFrame()

        assertEquals(1, answers.turnedOff)
        assertEquals(1, answers.closed)
        compose.onNodeWithText(close).assertDoesNotExist()
    }

    @Test
    fun playStartsTheNextSide() {
        val answers = show()

        compose.onNodeWithText(play).performClick()
        compose.mainClock.advanceTimeByFrame()

        assertEquals(1, answers.played)
        assertEquals(0, answers.closed)
        assertEquals(0, answers.turnedOff)
        compose.onNodeWithText(play).assertDoesNotExist()
    }

    /** The side prompt with a countdown to the next side, which starts at 15 seconds. */
    private fun countingPrompt(): SidePausePrompt {
        val side = PreviewData.sidePausePrompt()
        return side.copy(
            prompt =
                side.prompt.copy(
                    countdown =
                        BridgeCountdown(
                            key = "core.playback.pause.side_ended.countdown",
                            until = Instant.ofEpochMilli(15_000L),
                        ),
                ),
        )
    }

    @Test
    fun aRunningCountdownShowsTheSecondsLeftToCoresDeadline() {
        show(prompt = countingPrompt(), nowMs = { 900L })

        compose.onNodeWithText("The next side starts in 15 seconds.").assertExists()
        compose.onNodeWithText(play).assertExists()
    }

    @Test
    fun aSecondPassingDrawsTheCountdownWithNoLayout() {
        var now = 900L
        show(prompt = countingPrompt(), nowMs = { now })
        compose.waitForIdle()
        val counter = WorkCounter.start { compose.mainClock.currentTime }

        // The last step loses a digit, so the line's width changes.
        for ((at, seconds) in listOf(1_900L to 14, 5_900L to 10, 6_900L to 9)) {
            now = at
            compose.mainClock.advanceTimeBy(1_000L)
            compose.onNodeWithText("The next side starts in $seconds seconds.").assertExists()
        }

        assertEquals(emptyMap<String, Int>(), counter.compositions())
        assertEquals(emptySet<String>(), counter.laidOut())
    }

    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE) // Text wraps as on a device.
    fun aCountdownWhoseSecondPassesAsItIsShownStillFitsItsBox() {
        var reads = 0
        // A second passes after the first read, which leaves 10 seconds. That read's next tick is a whole second away.
        show(prompt = countingPrompt(), nowMs = { if (reads++ == 0) 5_000L else 6_000L })

        val layouts = mutableListOf<TextLayoutResult>()
        compose
            .onNodeWithText("The next side starts in 10 seconds.")
            .performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layouts) }

        assertEquals(1, layouts.single().lineCount)
    }

    @Test
    fun aDiscPauseNamesDiscsInItsCheckbox() {
        show(prompt = PreviewData.discPausePrompt())

        compose.onNodeWithText("Pause between discs").assertIsOn()
        compose.onNodeWithText(checkboxLabel).assertDoesNotExist()
    }

    @Test
    fun aPauseThatWaitsForPlayShowsNoCountdown() {
        show()

        compose.onNodeWithText("The next side starts", substring = true).assertDoesNotExist()
    }
}
