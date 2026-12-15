package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.TestImages
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType

/** The album page's cover button is named by the album's title, once, whether or not the cover's image shows. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AlbumCoverButtonTest {
    @get:Rule
    val compose = createComposeRule()

    private val cover = BridgeImageRef(id = "rel-1", version = "1", imageType = BridgeLibraryImageType.COVER)
    private var galleryOpens = 0

    @Test
    fun aReleaseWithPicturesAndNoCoverNamesTheButton() {
        show(cover = null) { error("a release with no cover reads nothing") }

        assertNamedButtonOpensTheGallery()
    }

    @Test
    fun aCoverStillLoadingNamesTheButton() {
        show(cover) { awaitCancellation() }

        assertNamedButtonOpensTheGallery()
    }

    @Test
    fun aLoadedCoverNamesTheButtonOnce() {
        show(cover) { TestImages.png(64) }

        assertNamedButtonOpensTheGallery()
    }

    private fun assertNamedButtonOpensTheGallery() {
        compose
            .onNodeWithContentDescription(TITLE)
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.ContentDescription, listOf(TITLE)))
            .performClick()

        assertEquals(1, galleryOpens)
    }

    private fun show(
        cover: BridgeImageRef?,
        read: suspend () -> ByteArray?,
    ) {
        val store = ImageStore(fetchLibraryImageBytes = { _, _ -> read() }, dispatcher = Dispatchers.Unconfined)
        val detail = BridgeFixtures.albumDetail(BridgeFixtures.album(id = "alb-1", title = TITLE))
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides store) {
                    AndroidAlbumHeader(
                        detail = detail,
                        cover = cover,
                        galleryItemCount = 2u,
                        onShowGallery = { galleryOpens++ },
                        onShowWhere = {},
                        onSelectRelease = {},
                        shownRating = { detail.rating },
                    )
                }
            }
        }
        compose.waitForIdle()
    }

    private companion object {
        const val TITLE = "Album Title"
    }
}
