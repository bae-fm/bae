package fm.bae.app.shots

import org.junit.Test

/** The shots of the gallery's boards: the album's cover opened on the first of its pictures, while a picture loads,
 *  and after one failed to zoom. */
class GalleryBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumLightbox() = shot("android.album.lightbox") { Opened("Your files:front.jpg") }

    @Test
    fun androidAlbumLightboxLoading() =
        shot("android.album.lightbox.loading", enterMillis = SPINNER_ARC_MILLIS) {
            Opened("Your files:front.jpg", never = setOf("Your files:front.jpg"))
        }

    @Test
    fun androidAlbumLightboxZoomFailed() =
        shot("android.album.lightbox.zoom-failed") {
            Opened("Your files:front.jpg", failing = setOf("Your files:front.jpg"))
        }
}
