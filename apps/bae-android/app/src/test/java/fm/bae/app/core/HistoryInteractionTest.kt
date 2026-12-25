package fm.bae.app.core

import android.content.Intent
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDay
import java.util.TimeZone

/** A fake core whose History lists one play, of the album's first track. */
class HistoryWithAPlayApp : FakeCoreTestApp() {
    override val core get() = FakeCoreState.runLibrary(plays = listOf(FakeCoreState.play(RunLibrary.track(1, 1))))
}

/** A fake core whose History lists a play of each of two days, under a clock that a test moves on. */
class HistoryOfTwoDaysApp : FakeCoreTestApp() {
    var now = FakeCoreState.NOW_MS

    override val nowMs: () -> Long get() = { now }

    override val core get() =
        FakeCoreState.runLibrary(
            plays =
                listOf(
                    FakeCoreState.play(RunLibrary.track(1, 1)).copy(playedOn = BridgeDay(2026, 6u, 15u)),
                    FakeCoreState.play(RunLibrary.track(1, 2)).copy(
                        id = "play-2",
                        startedAt = FakeCoreState.NOW_MS - 25 * 60 * 60 * 1000L,
                        playedOn = BridgeDay(2026, 6u, 14u),
                    ),
                ),
        )
}

/**
 * The person's interactions with the History screen, in the app's own activity over a fake core. The run's library
 * starts with no plays; a test that needs plays runs over [HistoryWithAPlayApp] or [HistoryOfTwoDaysApp].
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class HistoryInteractionTest : InteractionOnFake() {
    private val played = twelveDiscTrack(1, 1)
    private val playedBefore = twelveDiscTrack(1, 2)
    private val zoneBefore = TimeZone.getDefault()

    @After
    fun restoreTheTimeZone() = TimeZone.setDefault(zoneBefore)

    @Before
    fun openTheLibrary() = openLibrary()

    /** Opens History over [HistoryOfTwoDaysApp] for a viewer in UTC, to whom its plays are of today and yesterday. */
    private fun openHistoryOfTwoDays() {
        TimeZone.setDefault(TimeZone.getTimeZone("UTC"))
        chooseFromPersonMenu("History")
        compose.onNodeWithText("Today").assertIsDisplayed()
        compose.onNodeWithText("Yesterday").assertIsDisplayed()
    }

    /** Sends the app [action], as the system does when the day or the time zone changes. */
    private fun send(action: String) = compose.activity.application.sendBroadcast(Intent(action))

    /** Checks that the newer play is under *Yesterday* and the older one under its date. */
    private fun assertBothPlaysAreADayOlder() {
        compose.onNodeWithText("Today").assertDoesNotExist()
        val tops =
            listOf("Yesterday", played, "Sunday, June 14, 2026", playedBefore)
                .map {
                    compose
                        .onNodeWithText(it)
                        .fetchSemanticsNode()
                        .boundsInRoot.top
                }
        assertEquals(tops.sorted(), tops)
    }

    @Test
    @Config(application = HistoryOfTwoDaysApp::class)
    fun theDayHeadingsChangeAsTheDayChanges() {
        openHistoryOfTwoDays()
        perform(
            Interaction.CHANGE_DAY_UNDER_HISTORY,
            action = {
                (compose.activity.application as HistoryOfTwoDaysApp).now += 24 * 60 * 60 * 1000L
                send(Intent.ACTION_DATE_CHANGED)
            },
            shows = { assertBothPlaysAreADayOlder() },
        )
    }

    @Test
    @Config(application = HistoryOfTwoDaysApp::class)
    fun aPlaysTimeAndHeadingFollowTheTimeZone() {
        openHistoryOfTwoDays()
        compose.onNodeWithText("12:00 PM").assertIsDisplayed()
        perform(
            Interaction.CHANGE_TIME_ZONE_UNDER_HISTORY,
            action = {
                // Fourteen hours ahead of UTC, where the fake's noon is in the next day.
                TimeZone.setDefault(TimeZone.getTimeZone("Pacific/Kiritimati"))
                send(Intent.ACTION_TIMEZONE_CHANGED)
            },
            shows = {
                compose.onNodeWithText("2:00 AM").assertIsDisplayed()
                compose.onNodeWithText("1:00 AM").assertIsDisplayed()
                assertBothPlaysAreADayOlder()
            },
        )
    }

    /** Opens History, which lists the play of [played]. */
    private fun openHistoryWithAPlay() = chooseFromPersonMenu("History")

    @Test
    fun choosingHistoryInThePersonsMenuSaysThereAreNoPlays() {
        compose.onNodeWithContentDescription("Your menu").performClick()
        perform(
            Interaction.OPEN_HISTORY,
            action = { compose.onNodeWithText("History").performClick() },
            shows = {
                compose.onNodeWithText("No plays yet").assertIsDisplayed()
                compose.onNodeWithText("Everyone").assertIsDisplayed()
            },
        )
    }

    @Test
    fun theWhoseMenuListsEveryoneFirst() {
        chooseFromPersonMenu("History")
        perform(
            Interaction.OPEN_WHOSE_MENU,
            action = { compose.onNodeWithText("Everyone").performClick() },
            // The bar's choice and the menu's first item both say Everyone.
            shows = { compose.onAllNodesWithText("Everyone").assertCountEquals(2) },
        )
    }

    @Test
    fun choosingEveryoneClosesTheMenuAndKeepsEveryone() {
        chooseFromPersonMenu("History")
        compose.onNodeWithText("Everyone").performClick()
        compose.waitForIdle()
        perform(
            Interaction.CHOOSE_WHOSE_PLAYS,
            action = { compose.onAllNodesWithText("Everyone")[1].performClick() },
            shows = {
                compose.onAllNodesWithText("Everyone").assertCountEquals(1)
                compose.onNodeWithText("No plays yet").assertIsDisplayed()
            },
        )
    }

    @Test
    @Config(application = HistoryWithAPlayApp::class)
    fun aPlayShowsUnderTodayWithItsTrack() {
        compose.onNodeWithContentDescription("Your menu").performClick()
        perform(
            Interaction.OPEN_HISTORY_WITH_A_PLAY,
            action = { compose.onNodeWithText("History").performClick() },
            shows = {
                compose.onNodeWithText("Today").assertIsDisplayed()
                compose.onNodeWithText(played).assertIsDisplayed()
            },
        )
    }

    @Test
    @Config(application = HistoryWithAPlayApp::class)
    fun aTapOnAPlayOpensItsAlbum() {
        openHistoryWithAPlay()
        perform(
            Interaction.OPEN_PLAY_ALBUM,
            action = { compose.onNodeWithText(played).performClick() },
            shows = { compose.onAllNodesWithText(twelveDiscTrack(1, 2)).onFirst().assertIsDisplayed() },
        )
    }

    @Test
    @Config(application = HistoryWithAPlayApp::class)
    fun goToAlbumInAPlaysMenuOpensItsAlbum() {
        openHistoryWithAPlay()
        compose.onNodeWithText(played).performTouchInput { longClick() }
        perform(
            Interaction.OPEN_PLAY_ALBUM_FROM_MENU,
            action = { compose.onNodeWithText("Go to album").performClick() },
            shows = { compose.onAllNodesWithText(twelveDiscTrack(1, 2)).onFirst().assertIsDisplayed() },
        )
    }
}
