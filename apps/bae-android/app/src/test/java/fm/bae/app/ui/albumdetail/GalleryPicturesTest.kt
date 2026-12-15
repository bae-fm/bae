package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.shots.boardGallery
import fm.bae.app.shots.lowercaseTypeKey
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeRemoteImageSet

/** The gallery draws the groups core hands over, in core's order, and names each picture for what it shows. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryPicturesTest {
    private val context = ApplicationProvider.getApplicationContext<Application>()

    @Test
    fun theGroupsComeInCoresOrderUnderTheirSourcesNames() {
        val pictures = context.galleryPictures(boardGallery(), ::lowercaseTypeKey, BugReports())

        assertEquals(
            listOf("Your files", "Embedded"),
            pictures.groups.map { it.name },
        )
        assertEquals(listOf("front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"), pictures.groups[0].pictures.map { it.name })
        assertEquals(listOf("Front", "Back"), pictures.groups[1].pictures.map { it.name })
        assertEquals(pictures.groups.flatMap { it.pictures }, pictures.pictures)
    }

    @Test
    fun aPictureThatIsNoReleaseImageIsReportedAndKeptWithNoBytes() {
        val gallery = boardGallery("Your files:front.jpg")
        val first = gallery.groups.first()
        val remote = BridgeCoverImageSource.Remote(BridgeRemoteImageSet(url = "https://example.test/a.jpg", downscaled = emptyList()))
        val broken = gallery.copy(groups = listOf(first.copy(pictures = listOf(first.pictures.first().copy(image = remote)))))

        val pictures = context.galleryPictures(broken, ::lowercaseTypeKey, BugReports()).pictures

        assertEquals(listOf(null), pictures.map { it.content })
        assertEquals(listOf("front.jpg"), pictures.map { it.name })
    }
}
