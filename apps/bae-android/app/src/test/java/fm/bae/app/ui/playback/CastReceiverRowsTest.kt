package fm.bae.app.ui.playback

import android.app.Application
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.CastStart
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.CastReceiverPlace
import fm.bae.app.ui.components.CastReceiverRows
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_playback.BridgeRendererKind

/** One row per receiver, wherever receivers are listed: the one cast to says so and offers Disconnect, the rest cast on a tap. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class CastReceiverRowsTest {
    @get:Rule
    val compose = createComposeRule()

    private val livingRoom =
        BridgeCastReceiver(
            id = "living-room",
            name = "Living Room",
            kind = BridgeRendererKind.CAST,
            model = null,
            address = "192.168.1.40",
            takesVolume = true,
        )
    private val kitchen =
        BridgeCastReceiver(
            id = "kitchen",
            name = "Kitchen",
            kind = BridgeRendererKind.AIR_PLAY,
            model = null,
            address = "192.168.1.40",
            takesVolume = true,
        )

    private fun found(vararg receivers: BridgeCastReceiver) = BridgeFixtures.listedReceivers(found = receivers.toList())

    private fun setRows(
        receivers: List<BridgeListedCastReceiver>,
        connecting: CastStart.Connecting? = null,
        place: CastReceiverPlace = CastReceiverPlace.PICKER,
        onDisconnect: () -> Unit = {},
        onCast: (BridgeCastReceiver) -> Unit = {},
    ) {
        compose.setContent {
            TestTheme {
                Column {
                    CastReceiverRows(
                        place = place,
                        receivers = receivers,
                        listsNothing = receivers.isEmpty(),
                        connecting = connecting,
                        onCast = onCast,
                        onDisconnect = onDisconnect,
                        looking = "Looking for devices…",
                    )
                }
            }
        }
    }

    @Test
    fun theReceiverPlayingSaysPlayingAndOffersDisconnect() {
        setRows(BridgeFixtures.listedReceivers(casting = livingRoom, found = listOf(kitchen)))

        compose.onNodeWithText("Playing").assertIsDisplayed()
        compose.onAllNodesWithText("Disconnect").assertCountEquals(1)
        compose.onNodeWithText("AirPlay").assertIsDisplayed()
    }

    @Test
    fun thePickerHasNoMenuOnItsRows() {
        setRows(BridgeFixtures.listedReceivers(casting = livingRoom, found = listOf(kitchen)))

        compose.onAllNodesWithContentDescription("Options for Living Room").assertCountEquals(0)
        compose.onAllNodesWithContentDescription("Options for Kitchen").assertCountEquals(0)
    }

    @Test
    fun everyRowOnThePageHasAMenuWithDetailsAndOnlyTheCastToRowOffersDisconnect() {
        var disconnected = 0
        setRows(
            BridgeFixtures.listedReceivers(casting = livingRoom, found = listOf(kitchen)),
            place = CastReceiverPlace.PAGE,
            onDisconnect = { disconnected++ },
        )

        compose.onNodeWithContentDescription("Options for Living Room").assertIsDisplayed()
        compose.onAllNodesWithContentDescription("More").assertCountEquals(0)
        compose.onAllNodesWithText("Disconnect").assertCountEquals(0)

        compose.onNodeWithContentDescription("Options for Kitchen").performClick()
        compose.onNodeWithText("Details…").assertIsDisplayed()
        compose.onAllNodesWithText("Disconnect").assertCountEquals(0)
        compose.onNodeWithText("Details…").performClick()
        compose.waitForIdle()

        compose.onAllNodesWithText("Kitchen").assertCountEquals(2)
        compose.onNodeWithText("Type").assertIsDisplayed()
        compose.onNodeWithText("Model").assertDoesNotExist()
        compose.onNodeWithText("Address").assertIsDisplayed()
        compose.onNodeWithText("192.168.1.40").assertIsDisplayed()
        assertEquals(0, disconnected)
    }

    @Test
    fun theCastToRowsMenuDisconnects() {
        var disconnected = 0
        setRows(
            BridgeFixtures.listedReceivers(casting = livingRoom, found = emptyList()),
            place = CastReceiverPlace.PAGE,
            onDisconnect = { disconnected++ },
        )

        compose.onNodeWithContentDescription("Options for Living Room").performClick()
        compose.onNodeWithText("Details…").assertIsDisplayed()
        compose.onNodeWithText("Disconnect").performClick()

        assertEquals(1, disconnected)
    }

    @Test
    fun detailsShowAStatedModel() {
        setRows(
            BridgeFixtures.listedReceivers(found = listOf(livingRoom.copy(model = "Nest Audio"))),
            place = CastReceiverPlace.PAGE,
        )

        compose.onNodeWithContentDescription("Options for Living Room").performClick()
        compose.onNodeWithText("Details…").performClick()
        compose.waitForIdle()

        compose.onNodeWithText("Model").assertIsDisplayed()
        compose.onNodeWithText("Nest Audio").assertIsDisplayed()
    }

    @Test
    fun tappingAnotherReceiverCastsToIt() {
        val cast = mutableListOf<String>()
        setRows(BridgeFixtures.listedReceivers(casting = livingRoom, found = listOf(kitchen))) { cast += it.id }

        compose.onNodeWithText("Living Room").performClick()
        assertEquals(emptyList<String>(), cast)

        compose.onNodeWithText("Kitchen").performClick()
        assertEquals(listOf("kitchen"), cast)
    }

    /** Discovery runs while the places that list receivers are open, so an empty list is still looking. */
    @Test
    fun anEmptyListIsStillLookingAndReceiversAppearAsFound() {
        var receivers by mutableStateOf(found())
        compose.setContent {
            TestTheme {
                Column {
                    CastReceiverRows(
                        place = CastReceiverPlace.PICKER,
                        receivers = receivers,
                        listsNothing = receivers.isEmpty(),
                        connecting = null,
                        onCast = {},
                        onDisconnect = {},
                        looking = "Looking for devices…",
                    )
                }
            }
        }

        compose.onNodeWithText("Looking for devices…").assertIsDisplayed()

        receivers = found(kitchen)
        compose.waitForIdle()

        compose.onNodeWithText("Kitchen").assertIsDisplayed()
        compose.onNodeWithText("Looking for devices…").assertDoesNotExist()
    }

    /**
     * Connecting can take a while, so the row of the receiver bae connects to says so until the cast starts, and
     * says to accept bae on it while its owner decides.
     */
    @Test
    fun theReceiverConnectingSaysSoOnItsRow() {
        var connecting by mutableStateOf<CastStart.Connecting?>(null)
        compose.setContent {
            TestTheme {
                Column {
                    CastReceiverRows(
                        place = CastReceiverPlace.PICKER,
                        receivers = found(kitchen),
                        listsNothing = false,
                        connecting = connecting,
                        onCast = {},
                        onDisconnect = {},
                        looking = "Looking for devices…",
                    )
                }
            }
        }

        compose.onNodeWithText("Connecting…").assertDoesNotExist()
        compose.onNodeWithText("AirPlay").assertIsDisplayed()

        connecting = CastStart.Connecting(kitchen, ownerDeciding = false)
        compose.waitForIdle()
        compose.onNodeWithText("Connecting…").assertIsDisplayed()
        compose.onNodeWithText("AirPlay").assertDoesNotExist()

        connecting = CastStart.Connecting(kitchen, ownerDeciding = true)
        compose.waitForIdle()
        compose.onNodeWithText("Accept on Kitchen…").assertIsDisplayed()
        compose.onNodeWithText("Connecting…").assertDoesNotExist()
    }
}
