package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.data.LiveValue
import org.junit.Test

private const val FRONT = "Your files:front.jpg"
private const val OPENS_SPREAD = "Your files:booklet.jpg"
private const val EMBEDDED_COVER = "Embedded:Front"

/** The component shots of `AndroidLightbox`, one for each row of its preview. */
class AndroidLightboxShots : BaeBoardShot() {
    @Test
    fun androidComponentLightboxImage() = shot("android.component.lightbox.image") { Opened(FRONT) }

    @Test
    fun androidComponentLightboxSpreadShown() = shot("android.component.lightbox.spread-shown") { Opened(OPENS_SPREAD) }

    @Test
    fun androidComponentLightboxEmbeddedCover() =
        shot("android.component.lightbox.embedded-cover") {
            Opened(EMBEDDED_COVER, cover = EMBEDDED_COVER)
        }

    @Test
    fun androidComponentLightboxLoading() =
        shot("android.component.lightbox.loading", enterMillis = SPINNER_ARC_MILLIS) { Opened(FRONT, never = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxLoadingShareKnown() =
        shot("android.component.lightbox.loading-share-known", enterMillis = SPINNER_ARC_MILLIS) {
            Opened(FRONT, never = setOf(FRONT), readShare = 0.4)
        }

    @Test
    fun androidComponentLightboxFailed() = shot("android.component.lightbox.failed") { Opened(FRONT, unreadable = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxFailedDetails() =
        shot("android.component.lightbox.failed-details") { Opened(FRONT, failing = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxOneImage() = shot("android.component.lightbox.one-image") { Opened(FRONT, groups = "Your files:front.jpg") }
}

/** The lightbox of a board's release opened on the picture [opens] names, as `Source:name`, with the pictures `groups`
 *  names. */
@Composable
internal fun Opened(
    opens: String,
    groups: String = GALLERY_SAMPLE,
    cover: String = FRONT,
    downloading: Set<String> = emptySet(),
    never: Set<String> = emptySet(),
    failing: Set<String> = emptySet(),
    unreadable: Set<String> = emptySet(),
    readShare: Double? = null,
) = GalleryScene(
    store = galleryStore(opens, downloading, never, failing, unreadable, readShare),
    read = LiveValue.Current(boardGallery(groups, cover = cover, selected = opens)),
)
