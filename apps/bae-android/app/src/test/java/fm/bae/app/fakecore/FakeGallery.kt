package fm.bae.app.fakecore

import android.graphics.BitmapFactory
import android.net.Uri
import fm.bae.app.FIRST_PICTURE
import uniffi.bae_bridge.BridgePictureTiles
import uniffi.bae_bridge.BridgeTileLevel
import uniffi.bae_bridge_albums.BridgePictureName
import uniffi.bae_bridge_albums.BridgeReleaseGallery
import uniffi.bae_bridge_albums.BridgeReleaseGalleryRequest
import uniffi.bae_bridge_albums.BridgeReleaseGallerySnapshot
import uniffi.bae_bridge_albums.BridgeReleasePicture
import uniffi.bae_bridge_albums.BridgeReleasePictureGroup
import uniffi.bae_bridge_albums.ReleaseGallerySubscription
import uniffi.bae_bridge_albums.bridgeFakeReleaseGalleryShown
import uniffi.bae_bridge_shared.BridgeCoverChoice
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeCoverKey
import uniffi.bae_bridge_shared.BridgeCoverSelection
import uniffi.bae_bridge_shared.BridgeGalleryGroupKind
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_albums.NoHandle as AlbumsNoHandle

/** The pictures of a fake release's gallery: image files named by their file names, as core sends a release's own. */
internal object ReleaseGalleryPictures {
    /** The key of the image file [name]. */
    fun key(name: String): BridgeCoverKey = BridgeCoverKey.File(name)

    /**
     * The gallery of [releaseId] over the image files [names], shown on the picture [focus] names, or on the first for
     * none. The first picture is the release's saved cover, which with [discogsCover] is a Discogs image in the *Cover*
     * group, its notice opening that page.
     */
    fun gallery(
        releaseId: String,
        names: List<String>,
        focus: BridgeCoverKey?,
        discogsCover: Uri?,
    ): BridgeReleaseGallery? {
        if (names.isEmpty()) return null
        val pictures =
            names.mapIndexed { place, name ->
                BridgeReleasePicture(
                    key = key(name),
                    image = BridgeCoverImageSource.ReleaseImage(releaseId, BridgeGallerySource.ReleaseFile(name)),
                    name = BridgePictureName.File(name),
                    choice =
                        if (place == 0) {
                            BridgeCoverChoice.Cover
                        } else {
                            BridgeCoverChoice.Offered(BridgeCoverSelection.ReleaseImage(name))
                        },
                )
            }
        val saved = if (discogsCover == null) emptyList() else pictures.take(1)
        val files = pictures.drop(saved.size)
        val groups =
            listOf(
                BridgeReleasePictureGroup(BridgeGalleryGroupKind.COVER, saved.size.toUInt(), discogsCover, saved),
                BridgeReleasePictureGroup(BridgeGalleryGroupKind.RELEASE_FILES, files.size.toUInt(), null, files),
            ).filter { it.pictures.isNotEmpty() }
        val gallery =
            BridgeReleaseGallery(
                groups = groups,
                cover = pictures.first().key,
                showsStrip = pictures.size > 1,
                keepsDiscogsLine = discogsCover != null,
                shown = null,
            )
        return gallery.copy(shown = bridgeFakeReleaseGalleryShown(gallery, focus))
    }

    /** The bytes of the picture [name]: the design system's artwork for [FIRST_PICTURE], another artwork for any other picture. */
    fun bytes(name: String): ByteArray {
        val artwork = if (name == FIRST_PICTURE) "Copper Sky.jpg" else "Driftwood.jpg"
        return checkNotNull(
            ReleaseGalleryPictures::class.java.classLoader?.getResourceAsStream(artwork),
        ) { "the test has no artwork $artwork" }
            .use { it.readBytes() }
    }

    /** The tiles of a picture's bytes: one level of its own size, cut into one tile. */
    fun tiles(name: String): BridgePictureTiles {
        val bytes = bytes(name)
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
        return BridgePictureTiles(
            tileEdge = TILE_EDGE,
            levels = listOf(BridgeTileLevel(bounds.outWidth.toUInt(), bounds.outHeight.toUInt(), columns = 1u, rows = 1u)),
        )
    }

    private const val TILE_EDGE = 512u
}

/**
 * The read of a release's gallery: each [setRelease] owes the gallery of the release shown on the picture the person
 * focused, and records the request. The read owes nothing until a release is named.
 */
internal class FakeReleaseGallerySubscription(
    line: AnswerLine?,
    private val galleryOf: (releaseId: String, focus: BridgeCoverKey?) -> BridgeReleaseGallery?,
) : ReleaseGallerySubscription(AlbumsNoHandle) {
    private val pulls = PullChannel<BridgeReleaseGallerySnapshot>(line)
    private val recorded = mutableListOf<Pair<String?, BridgeCoverKey?>>()

    /** The releases and pictures the app pointed the read at, in order. */
    val requests: List<Pair<String?, BridgeCoverKey?>> get() = synchronized(recorded) { recorded.toList() }

    override fun setRelease(
        releaseId: String?,
        focus: BridgeCoverKey?,
    ) {
        synchronized(recorded) { recorded += releaseId to focus }
        if (releaseId != null) {
            pulls.deliver(BridgeReleaseGallerySnapshot(BridgeReleaseGalleryRequest(releaseId, focus), galleryOf(releaseId, focus)))
        }
    }

    override suspend fun next(): BridgeReleaseGallerySnapshot = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
