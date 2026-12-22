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
import fm.bae.app.ui.albumpage.AndroidThumbnailStrip
import fm.bae.app.ui.albumpage.galleryPictures
import org.junit.Test

private const val FIRST = "Your files:front.jpg"

/** The component shots of `AndroidThumbnailStrip`, one for each row of its preview. */
class AndroidThumbnailStripShots : BaeBoardShot() {
    @Test
    fun androidComponentThumbnailStripFirst() = component("android.component.thumbnail-strip.first") { Strip(FIRST) }

    @Test
    fun androidComponentThumbnailStripSpreadShown() =
        component("android.component.thumbnail-strip.spread-shown") { Strip("Your files:booklet.jpg") }
}

/** The strip of a board's pictures on the gallery's backdrop, with the picture [shown] named as `Source:name`. */
@Composable
private fun Strip(
    shown: String,
    groups: String = GALLERY_SAMPLE,
    downloading: Set<String> = emptySet(),
) {
    val gallery = boardGallery(groups, cover = shown)
    val pictures = LocalContext.current.galleryPictures(gallery, ::lowercaseTypeKey, BugReports())
    CompositionLocalProvider(LocalImageStore provides galleryStore(shown, downloading)) {
        Box(modifier = Modifier.fillMaxWidth().background(BaeTheme.colors.backdrop)) {
            AndroidThumbnailStrip(
                groups = pictures.groups,
                shown = gallery.shown!!.picture.key,
                onShow = {},
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
