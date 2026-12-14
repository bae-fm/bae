package fm.bae.app.ui.settings

import android.app.Application
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.creditLineNamed
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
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
        compose.setContent { TestTheme { Page(listOf(row("Copper Sky", BridgePhoneReleasePlace.IN_CLOUD))) } }

        compose.onNodeWithText("Copper Sky").assertExists()
        compose.onNodeWithText("Odile Fen · 388 MB").assertExists()
        compose.onNodeWithText("In cloud").assertExists()
        compose.onNodeWithText("1 release · 388 MB").assertExists()
    }

    @Test
    fun anEmptyListKeepsItsCountLineAndSaysThereAreNoReleases() {
        compose.setContent { TestTheme { Page(emptyList()) } }

        compose.onNodeWithText("0 releases · 0 B").assertExists()
        compose.onNodeWithText("No releases").assertExists()
    }

    @Test
    fun theControlAsksForTheFilterTheChosenSegmentNames() {
        val chosen = mutableListOf<Int>()
        compose.setContent { TestTheme { Page(emptyList(), onSelect = chosen::add) } }

        compose.onNodeWithText("Not pinned").performClick()

        assertEquals(listOf(2), chosen)
    }

    @Composable
    private fun Page(
        releases: List<BridgePhoneReleaseRow>,
        onSelect: (Int) -> Unit = {},
    ) = CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
        AndroidStorageReleases(selected = 0, onSelect = onSelect, onBack = {}) {
            AndroidReleaseList(
                count = releases.size,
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
