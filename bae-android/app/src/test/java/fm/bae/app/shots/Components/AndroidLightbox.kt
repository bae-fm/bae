package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.data.LiveValue
import org.junit.Test

private const val FRONT = "Release files:front.jpg"
private const val OPENS_SPREAD = "Release files:booklet.jpg"
private const val CATALOG_COVER = "Cover Art Archive:Front"
private const val EMBEDDED_COVER = "Embedded:Front"
private const val NO_LIST = "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Discogs:;Cover Art Archive:"

/** The component shots of `AndroidLightbox`, one for each row of its preview. */
class AndroidLightboxShots : BaeBoardShot() {
    @Test
    fun androidComponentLightboxImage() = shot("android.component.lightbox.image") { Opened(FRONT) }

    @Test
    fun androidComponentLightboxSpreadShown() = shot("android.component.lightbox.spread-shown") { Opened(OPENS_SPREAD) }

    @Test
    fun androidComponentLightboxCatalogCoverCatalogsLoading() =
        shot("android.component.lightbox.catalog-cover-catalogs-loading") {
            Opened(CATALOG_COVER, downloading = setOf("Discogs", "Cover Art Archive"))
        }

    @Test
    fun androidComponentLightboxEmbeddedCoverNoStoredList() =
        shot("android.component.lightbox.embedded-cover-no-stored-list") {
            Opened(EMBEDDED_COVER, groups = NO_LIST, unlisted = setOf("Discogs", "Cover Art Archive"))
        }

    @Test
    fun androidComponentLightboxCatalogCoverNoStoredList() =
        shot("android.component.lightbox.catalog-cover-no-stored-list") {
            Opened(
                CATALOG_COVER,
                groups = NO_LIST.removeSuffix("Cover Art Archive:") + "Cover Art Archive:Front",
                unlisted = setOf("Discogs", "Cover Art Archive"),
            )
        }

    @Test
    fun androidComponentLightboxLoading() = shot("android.component.lightbox.loading") { Opened(FRONT, never = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxFailed() = shot("android.component.lightbox.failed") { Opened(FRONT, unreadable = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxFailedDetails() =
        shot("android.component.lightbox.failed-details") { Opened(FRONT, failing = setOf(FRONT)) }

    @Test
    fun androidComponentLightboxOneImage() =
        shot("android.component.lightbox.one-image") { Opened(FRONT, groups = "Release files:front.jpg") }
}

/** The lightbox of a board's release opened on the picture [opens] names, as `Source:name`, with the pictures `groups`
 *  names. */
@Composable
internal fun Opened(
    opens: String,
    groups: String = GALLERY_SAMPLE,
    unlisted: Set<String> = emptySet(),
    downloading: Set<String> = emptySet(),
    never: Set<String> = emptySet(),
    failing: Set<String> = emptySet(),
    unreadable: Set<String> = emptySet(),
) = GalleryScene(
    store = galleryStore(opens, downloading, never, failing, unreadable),
    read = LiveValue.Current(boardGallery(groups, cover = opens, unlisted = unlisted)),
)
