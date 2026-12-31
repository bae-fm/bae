package fm.bae.app.ui.albumpage

import android.app.Application
import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.LocalPictureTileStore
import fm.bae.app.data.PictureTileStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.library.AndroidPersonLightbox
import kotlinx.coroutines.Dispatchers
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonGalleryGroup
import uniffi.bae_bridge_people.BridgePersonGalleryImage
import uniffi.bae_bridge_people.BridgePersonGalleryPicture

/** On a page wider than the picture's shape, as on a phone on its side, a lightbox shows the whole picture. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryImageFitTest {
    @get:Rule
    val compose = createComposeRule()

    /** Shows [lightbox], whose one picture is square, on a page twice as wide as tall. */
    private fun showsTheWholePicture(lightbox: @Composable () -> Unit) {
        val images =
            ImageStore(
                fetchReleaseImageBytes = { _, _, _ -> ByteArray(1) },
                fetchSourcePictureBytes = { ByteArray(1) },
                dispatcher = Dispatchers.Unconfined,
                decode = { _, _ -> Bitmap.createBitmap(16, 16, Bitmap.Config.ARGB_8888) },
            )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides images,
                    LocalPictureTileStore provides PictureTileStore(FakeAppHandle(), Dispatchers.Unconfined),
                    LocalBugReports provides BugReports(),
                    LocalErrorDisplays provides NoErrorDisplays,
                ) {
                    Box(Modifier.size(300.dp, 150.dp)) { lightbox() }
                }
            }
        }
        compose
            .onNode(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
            .assertWidthIsEqualTo(150.dp)
            .assertHeightIsEqualTo(150.dp)
    }

    @Test
    fun aPersonsPictureFitsAWidePage() {
        val image = BridgePersonGalleryImage.Source(BridgeFetchedSource.COMMONS, "https://example.test/picture")
        val picture = BridgePersonGalleryPicture(id = "picture", image = image, discogsPage = null, neighbours = null)
        val gallery =
            BridgePersonGallery.Pictures(
                groups = listOf(BridgePersonGalleryGroup.Source(BridgeFetchedSource.COMMONS, listOf(picture))),
                opensOn = picture,
                showsStrip = false,
                keepsDiscogsLine = false,
            )
        showsTheWholePicture {
            AndroidPersonLightbox(name = "Person", gallery = { LiveValue.Current(gallery) }, onRetry = {}, onDismiss = {})
        }
    }

    @Test
    fun aReleasesCoverFitsAWidePage() =
        showsTheWholePicture {
            AndroidLightbox(
                releaseId = "release",
                cover = PreviewData.imageRef(),
                gallery = GalleryAccess(read = { null }, focus = {}),
                onDismiss = {},
            )
        }
}
