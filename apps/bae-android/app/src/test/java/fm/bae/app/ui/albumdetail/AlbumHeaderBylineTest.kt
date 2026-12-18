package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The album page's byline puts one space on each side of the dot between the artist and the year. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AlbumHeaderBylineTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theArtistAndTheYearAreOneDotApart() {
        val detail = BridgeFixtures.albumDetail(BridgeFixtures.album(id = "alb-1").copy(year = 1992))
        val store =
            ImageStore(fetchLibraryImageBytes = {
                _,
                _,
                ->
                error("an album with no cover reads nothing")
            }, dispatcher = Dispatchers.Unconfined)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides store) {
                    AndroidAlbumHeader(
                        detail = detail,
                        cover = null,
                        galleryItemCount = 0u,
                        onShowGallery = {},
                        onShowWhere = {},
                        onSelectRelease = {},
                        shownRating = { detail.rating },
                    )
                }
            }
        }

        compose.onNodeWithText("Artist Name · 1992").assertExists()
    }
}
