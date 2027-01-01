package fm.bae.app.ui.albumpage

import android.app.Application
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** What the album page's confirmations say stays where, for a library in the cloud and for one that a computer keeps. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class KeptLibraryConfirmationsTest {
    @get:Rule
    val compose = createComposeRule()

    private val kept = LibraryHome.Computer("Ana’s Mac")

    @Test
    fun deletingAnAlbumFromTheCloudNamesIt() {
        compose.setContent { TestTheme { AndroidAlbumDelete(LibraryHome.Cloud, onConfirm = {}, onDismiss = {}) } }

        compose
            .onNodeWithText(
                "bae will permanently delete every release of this album from your devices and the cloud, and keep " +
                    "the original files in your folders.",
            ).assertExists()
    }

    @Test
    fun deletingAnAlbumThatAComputerKeepsNamesNoCloud() {
        compose.setContent { TestTheme { AndroidAlbumDelete(kept, onConfirm = {}, onDismiss = {}) } }

        compose
            .onNodeWithText(
                "bae will permanently delete every release of this album from your devices, and keep the original " +
                    "files in the folders they were imported from.",
            ).assertExists()
    }

    @Test
    fun unpinningSaysTheReleaseStaysOnTheComputer() {
        compose.setContent { TestTheme { AndroidAlbumUnpin(kept, onConfirm = {}, onDismiss = {}) } }

        compose
            .onNodeWithText(
                "bae will remove its files from this phone now. The release stays on Ana’s Mac and plays from there " +
                    "while it answers.",
            ).assertExists()
    }
}
