package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Tapping another library opens it in place of the one already open. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class LibrarySwitchedTest : LifecycleInteraction() {
    @Test
    fun theOtherLibraryOpens() {
        openLibrary()
        compose.openLibraries()

        perform(Interaction.SWITCH_LIBRARY, { compose.clickText(SECOND_LIBRARY) }) {
            compose.onAllNodesWithText(TWELVE_DISC_ALBUM).assertCountEquals(0)
            compose.requireShown("No albums yet")
            assertEquals(
                listOf(LifecycleCall.Open(SECOND_LIBRARY_ID, true), LifecycleCall.Close(RUN_LIBRARY_ID), ListLibraries),
                device.calls.takeLast(3),
            )
        }
    }

    @Test
    fun tappingALibraryOnWelcomeOpensIt() {
        openLibrary()
        compose.reachWelcome()
        compose.requireShown(LIBRARIES_LISTED)
        val before = device.calls.size

        perform(Interaction.OPEN_WELCOME_LIBRARY, { compose.clickText(SECOND_LIBRARY) }) {
            compose.onAllNodesWithText(LIBRARIES_LISTED).assertCountEquals(0)
            compose.requireShown("No albums yet")
            assertEquals(listOf(LifecycleCall.Open(SECOND_LIBRARY_ID, true), ListLibraries), device.calls.drop(before))
        }
    }
}
