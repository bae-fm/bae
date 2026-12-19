package fm.bae.app.shots

import org.junit.Test

/** The shots of the gallery's boards: the album's cover opened on the first of its pictures, while a picture loads,
 *  and after one failed to zoom. */
class GalleryBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumGallery() = shot("android.album.gallery") { Opened("Your files:front.jpg") }

    @Test
    fun androidAlbumGalleryLoading() =
        shot("android.album.gallery.loading", enterMillis = SPINNER_ARC_MILLIS) {
            Opened("Your files:front.jpg", never = setOf("Your files:front.jpg"))
        }

    @Test
    fun androidAlbumGalleryZoomFailed() =
        shot("android.album.gallery.zoom-failed") {
            Opened("Your files:front.jpg", failing = setOf("Your files:front.jpg"))
        }
}
