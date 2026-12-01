package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.BugReports
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.albumdetail.AndroidGalleryStrip
import fm.bae.app.ui.albumdetail.galleryPictures
import org.junit.Test

private const val FIRST = "Release files:front.jpg"

/** The component shots of `AndroidGalleryStrip`, one for each row of its preview. */
class AndroidGalleryStripShots : BaeBoardShot() {
    @Test
    fun androidComponentGalleryStripFirst() = component("android.component.gallery-strip.first") { Strip(FIRST) }

    @Test
    fun androidComponentGalleryStripSpreadShown() =
        component("android.component.gallery-strip.spread-shown") { Strip("Release files:booklet.jpg") }

    @Test
    fun androidComponentGalleryStripCoverFromACatalog() =
        component("android.component.gallery-strip.cover-from-a-catalog") { Strip("Cover Art Archive:Front") }

    @Test
    fun androidComponentGalleryStripPicturesLoading() =
        component("android.component.gallery-strip.pictures-loading") {
            Strip("Cover Art Archive:Front", downloading = setOf("Discogs", "Cover Art Archive"))
        }

    @Test
    fun androidComponentGalleryStripNoStoredList() =
        component("android.component.gallery-strip.no-stored-list") {
            Strip(FIRST, groups = NO_STORED_LIST, unlisted = setOf("Discogs", "Cover Art Archive"))
        }
}

private const val NO_STORED_LIST = "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Discogs:;Cover Art Archive:"

/** The strip of a board's pictures on the gallery's backdrop, with the picture [shown] named as `Source:name`. */
@Composable
private fun Strip(
    shown: String,
    groups: String = GALLERY_SAMPLE,
    unlisted: Set<String> = emptySet(),
    downloading: Set<String> = emptySet(),
) {
    val gallery = boardGallery(groups, cover = shown, unlisted = unlisted)
    val pictures = LocalContext.current.galleryPictures(gallery, ::lowercaseTypeKey, BugReports())
    CompositionLocalProvider(LocalImageStore provides galleryStore(shown, downloading)) {
        Box(modifier = Modifier.fillMaxWidth().background(BaeTheme.colors.backdrop)) {
            AndroidGalleryStrip(
                groups = pictures.groups,
                shown = gallery.shown!!.picture.key,
                onShow = {},
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
