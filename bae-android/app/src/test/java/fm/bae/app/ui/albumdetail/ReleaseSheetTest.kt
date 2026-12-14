package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_shared.BridgeReleaseName

/** The release button opens a sheet of the album's releases, which closes when the person picks one. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class ReleaseSheetTest {
    @get:Rule
    val compose =
        createComposeRule(
            effectContext =
                object : MotionDurationScale {
                    override val scaleFactor = 0f
                },
        )

    private val picked = mutableListOf<String>()

    @Test
    fun pickingAReleaseFromTheSheetPicksItAndClosesTheSheet() {
        show()

        compose.onNodeWithContentDescription("Release").performClick()

        val sheet = SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, "Release")
        compose.onNode(sheet).assertExists()
        compose.onNode(hasText("CD") and hasStateDescription("Selected")).assertExists()

        compose.onNodeWithText("LP").performClick()

        assertEquals(listOf("rel-other"), picked)
        compose.onNode(sheet).assertDoesNotExist()
    }

    private fun show() {
        val store = ImageStore(fetchLibraryImageBytes = { _, _ -> null }, dispatcher = Dispatchers.Unconfined)
        val one = BridgeFixtures.albumDetail(BridgeFixtures.album(id = "alb-1", title = "Album Title"))
        val detail =
            one.copy(
                choices =
                    one.choices.copy(
                        releases =
                            listOf(
                                BridgeReleaseChoice(id = "rel-shown", name = BridgeReleaseName.Named("CD")),
                                BridgeReleaseChoice(id = "rel-other", name = BridgeReleaseName.Named("LP")),
                                BridgeReleaseChoice(id = "rel-third", name = BridgeReleaseName.Named("Vinyl")),
                            ),
                        showsReleaseChoices = true,
                    ),
                release = one.release.copy(name = BridgeReleaseName.Named("CD")),
            )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides store) {
                    AndroidAlbumHeader(
                        detail = detail,
                        cover = null,
                        galleryItemCount = 0u,
                        onShowGallery = {},
                        onShowWhere = {},
                        onSelectRelease = { picked += it },
                        shownRating = { detail.rating },
                    )
                }
            }
        }
        compose.waitForIdle()
    }
}
