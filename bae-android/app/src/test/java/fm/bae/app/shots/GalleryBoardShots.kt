package fm.bae.app.shots

import org.junit.Test

/** The shots of the gallery's boards: the album's cover opened on the first of its pictures, while a picture loads,
 *  after one failed to zoom, while the catalogs' pictures download, and for a release whose catalogs have no stored
 *  list. */
class GalleryBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumGallery() = shot("android.album.gallery") { Opened("Release files:front.jpg") }

    @Test
    fun androidAlbumGalleryLoading() =
        shot("android.album.gallery.loading") {
            Opened("Release files:front.jpg", never = setOf("Release files:front.jpg"))
        }

    @Test
    fun androidAlbumGalleryZoomFailed() =
        shot("android.album.gallery.zoom-failed") {
            Opened("Release files:front.jpg", failing = setOf("Release files:front.jpg"))
        }

    @Test
    fun androidAlbumGalleryCatalogsLoading() =
        shot("android.album.gallery.catalogs-loading") {
            Opened("Cover Art Archive:Front", downloading = setOf("Discogs", "Cover Art Archive"))
        }

    @Test
    fun androidAlbumGalleryNoStoredList() =
        shot("android.album.gallery.no-stored-list") {
            Opened(
                "Cover Art Archive:Front",
                groups = "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Discogs:;Cover Art Archive:Front",
                unlisted = setOf("Discogs", "Cover Art Archive"),
            )
        }
}
