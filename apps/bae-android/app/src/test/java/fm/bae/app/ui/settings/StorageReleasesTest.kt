package fm.bae.app.ui.settings

import android.app.Application
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LibraryHome
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

/** The Releases page lists each release with where this phone keeps its files, and counts the list it shows. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class StorageReleasesTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun eachReleaseShowsItsCreditsSizeAndPlace() {
        compose.setContent { TestTheme { Page(listOf(row("Copper Sky", BridgePhoneReleasePlace.InCloud))) } }

        compose.onNodeWithText("Copper Sky").assertExists()
        compose.onNodeWithText("Odile Fen · 388 MB").assertExists()
        compose.onNodeWithText("In cloud").assertExists()
        compose.onNodeWithText("1 release · 388 MB").assertExists()
    }

    /** A release of a library that a computer keeps is on that computer, and the page names no cloud. */
    @Test
    fun aReleaseOnTheKeepingComputerNamesIt() {
        val releases = listOf(row("Copper Sky", BridgePhoneReleasePlace.InCloud))
        compose.setContent { TestTheme { Page(releases, home = LibraryHome.Computer("Ana’s Mac")) } }

        compose.onNodeWithText("On Ana’s Mac").assertExists()
        compose.onNodeWithText("In cloud").assertDoesNotExist()
    }

    @Test
    fun anEmptyListKeepsItsCountLineAndSaysThereAreNoReleases() {
        compose.setContent { TestTheme { Page(emptyList()) } }

        compose.onNodeWithText("0 releases · 0 B").assertExists()
        compose.onNodeWithText("No releases").assertExists()
    }

    @Composable
    private fun Page(
        releases: List<BridgePhoneReleaseRow>,
        home: LibraryHome = LibraryHome.Cloud,
    ) = CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
        AndroidStorageReleases(selected = 0, onSelect = {}, onBack = {}) {
            AndroidReleaseList(
                home = home,
                count = releases.size,
                positions = releases::size,
                totalSize = releases.sumOf { it.totalSize.toLong() }.toULong(),
                row = releases::getOrNull,
                listState = rememberLazyListState(),
            )
        }
    }

    private fun row(
        title: String,
        place: BridgePhoneReleasePlace,
    ) = BridgePhoneReleaseRow(
        releaseId = title,
        title = title,
        artistLine = creditLineNamed("Odile Fen"),
        totalSize = 388_000_000uL,
        place = place,
        cover = null,
    )
}
