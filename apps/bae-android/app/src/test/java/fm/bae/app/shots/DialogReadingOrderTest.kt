package fm.bae.app.shots

import fm.bae.app.ui.components.RemovalLoss
import fm.bae.app.ui.components.removeLibraryParts
import fm.bae.app.ui.welcome.WelcomeLibrariesScene
import org.junit.Assert.assertEquals
import org.junit.Test

/** The element list of a screen with a dialog over it. */
class DialogReadingOrderTest : BaeBoardShot() {
    @Test
    fun theScreenUnderADialogIsListedInTheOrderItHasWithoutTheDialog() {
        val screenOrder =
            compose.settleInBaeLook {
                InPlaceDialogScene(behind = { WelcomeLibrariesScene() }) {
                    removeLibraryParts(sceneLibrary, RemovalLoss.Counted(holdsUnsent = false), {}, {})
                }
            }
        val labels = compose.labelsInReadingOrder(screenOrder)

        // The dialog is a window of its own, which TalkBack reads first; the welcome under it keeps the order it has
        // with no dialog: the logo, its tagline, then the libraries.
        assertEquals(listOf("Cancel", "Remove"), labels.filter { it == "Cancel" || it == "Remove" })
        assertEquals(
            listOf("bae", "Your music, everywhere", "Your libraries", "Home music", "More", "Odile’s records", "More", "Add library"),
            labels.dropWhile { it != "bae" },
        )
    }
}
