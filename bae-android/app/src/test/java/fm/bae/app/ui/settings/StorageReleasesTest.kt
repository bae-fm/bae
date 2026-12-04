package fm.bae.app.ui.settings

import android.app.Application
import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgePhoneReleaseCounts
import uniffi.bae_bridge.BridgePhoneReleasePlace
import uniffi.bae_bridge.BridgePhoneReleaseRow

/** The Releases page lists each release with where this phone keeps its files, and counts the list it shows. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class StorageReleasesTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun eachReleaseShowsItsCreditsSizeAndPlace() {
        compose.setContent {
            TestTheme {
                Page(
                    ReleasesShown.Loaded(listOf(row("Copper Sky", BridgePhoneReleasePlace.IN_CLOUD)), counts(1)),
                )
            }
        }

        compose.onNodeWithText("Copper Sky").assertExists()
        compose.onNodeWithText("Odile Fen · 388 MB").assertExists()
        compose.onNodeWithText("In cloud").assertExists()
        compose.onNodeWithText("1 release · 388 MB").assertExists()
    }

    @Test
    fun anEmptyListSaysThereAreNoReleases() {
        compose.setContent { TestTheme { Page(ReleasesShown.Loaded(emptyList(), counts(0))) } }

        compose.onNodeWithText("No releases").assertExists()
        compose.onNodeWithText("0 releases", substring = true).assertExists()
    }

    @Test
    fun theControlAsksForTheFilterTheChosenSegmentNames() {
        val chosen = mutableListOf<Int>()
        compose.setContent { TestTheme { Page(ReleasesShown.Loading, onSelect = chosen::add) } }

        compose.onNodeWithText("Not pinned").performClick()

        assertEquals(listOf(2), chosen)
    }

    @Test
    fun aFailedReadShowsWhyInPlaceOfTheList() {
        compose.setContent { TestTheme { Page(ReleasesShown.Failed(DisplayError("couldn't read")) {}) } }

        compose.onNodeWithText("couldn't read").assertExists()
    }

    @Composable
    private fun Page(
        shown: ReleasesShown,
        onSelect: (Int) -> Unit = {},
    ) = AndroidStorageReleases(selected = 0, onSelect = onSelect, onBack = {}, shown = shown)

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

    private fun counts(releases: Int) =
        BridgePhoneReleaseCounts(
            releases = releases.toULong(),
            totalSize =
                if (releases ==
                    0
                ) {
                    0uL
                } else {
                    388_000_000uL
                },
        )
}
