package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.LocalPictureTileStore
import fm.bae.app.data.PictureReadFeed
import fm.bae.app.data.PictureTileStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeShareStream
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumpage.AndroidLightbox
import fm.bae.app.ui.albumpage.GalleryAccess
import fm.bae.fastvalues.feed
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import uniffi.bae_bridge_albums.BridgePictureName
import uniffi.bae_bridge_albums.BridgeReleaseGallery
import uniffi.bae_bridge_albums.BridgeReleasePicture
import uniffi.bae_bridge_albums.BridgeReleasePictureGroup
import uniffi.bae_bridge_albums.bridgeFakeReleaseGalleryShown
import uniffi.bae_bridge_shared.BridgeCoverChoice
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeCoverImageType
import uniffi.bae_bridge_shared.BridgeCoverKey
import uniffi.bae_bridge_shared.BridgeCoverSelection
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeGalleryGroupKind
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgePictureSlot
import uniffi.bae_bridge_shared.ShareChange

/** The release the gallery boards draw, and whose art their pictures show. */
private const val GALLERY_ALBUM = "Low Tide Hours"
private const val GALLERY_RELEASE = "rel-1"

/** The pictures the design system's gallery draws when a board names none: a phone downloads no catalog's pictures, so
 *  its release files and embedded pictures. */
internal const val GALLERY_SAMPLE = "Your files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back"

/**
 * A release's gallery as core hands it over for a board's `groups` (`Source:picture,picture;Other source:picture`, in
 * the order core lists them: the files, then the embedded pictures, which are all a phone's gallery has); [cover] is the
 * picture the release's cover is and the gallery shows, as `Source:name`.
 */
internal fun boardGallery(
    groups: String = GALLERY_SAMPLE,
    cover: String? = null,
    selected: String? = cover,
): BridgeReleaseGallery {
    val parsed =
        groups.split(';').map { group ->
            val source = group.substringBefore(':').trim()
            source to
                group
                    .substringAfter(':')
                    .split(',')
                    .map { it.trim() }
                    .filter { it.isNotEmpty() }
        }
    val coverName = cover ?: parsed.first().let { (source, names) -> "$source:${names.first()}" }
    val opens = selected ?: coverName

    fun picture(
        source: String,
        name: String,
        label: BridgePictureName,
        key: BridgeCoverKey,
    ): BridgeReleasePicture {
        val fileId = "$source:$name"
        return BridgeReleasePicture(
            key = key,
            image = BridgeCoverImageSource.ReleaseImage(GALLERY_RELEASE, BridgeGallerySource.ReleaseFile(fileId)),
            name = label,
            choice =
                if (fileId == coverName) {
                    BridgeCoverChoice.Cover
                } else {
                    BridgeCoverChoice.Offered(BridgeCoverSelection.ReleaseImage(fileId))
                },
        )
    }

    fun type(name: String) = BridgeCoverImageType.valueOf(name.uppercase())
    val drawn = mutableListOf<BridgeReleasePictureGroup>()
    for ((source, names) in parsed) {
        val (kind, pictures) =
            when (source) {
                "Your files" -> {
                    BridgeGalleryGroupKind.RELEASE_FILES to
                        names.map { picture(source, it, BridgePictureName.File(it), BridgeCoverKey.File("$source:$it")) }
                }

                "Embedded" -> {
                    BridgeGalleryGroupKind.EMBEDDED to
                        names.map {
                            picture(source, it, BridgePictureName.Embedded(type(it), 1u), BridgeCoverKey.Embedded("$source:$it"))
                        }
                }

                else -> {
                    error("a phone's gallery has release files and embedded pictures only, not $source")
                }
            }
        drawn += BridgeReleasePictureGroup(kind, pictures.size.toUInt(), null, pictures)
    }
    val flat = drawn.flatMap { it.pictures }
    val gallery =
        BridgeReleaseGallery(
            groups = drawn,
            cover = flat.first { it.choice == BridgeCoverChoice.Cover }.key,
            showsStrip = flat.size > 1,
            keepsDiscogsLine = false,
            shown = null,
        )
    val focus =
        flat
            .first { picture ->
                (picture.image as BridgeCoverImageSource.ReleaseImage).source == BridgeGallerySource.ReleaseFile(opens)
            }.key
    return gallery.copy(shown = bridgeFakeReleaseGalleryShown(gallery, focus))
}

/**
 * A store that draws each picture of a board's gallery as the board does: the art of [GALLERY_ALBUM], its own back,
 * disc or booklet for a scan. A picture named `Source:name` in [never] or in a source of [downloading], but the
 * one the gallery [opens] on, never arrives; one in [failing] fails with core's error, and one in [unreadable] arrives
 * as bytes this phone cannot decode. The library's read of a picture has got [readShare], or reports none for null.
 */
internal fun galleryStore(
    opens: String,
    downloading: Set<String> = emptySet(),
    never: Set<String> = emptySet(),
    failing: Set<String> = emptySet(),
    unreadable: Set<String> = emptySet(),
    readShare: Double? = null,
) = ImageStore(
    fetchReleaseImageBytes = { _, source, _ ->
        val picture = (source as BridgeGallerySource.ReleaseFile).fileId
        if (picture in never || (picture != opens && picture.substringBefore(':') in downloading)) awaitCancellation()
        if (picture in failing) throw BridgeException.Diagnostic(BridgeErrorCategory.Network, "dns error")
        if (picture in unreadable) byteArrayOf(1, 2, 3) else boardScan(picture.substringAfter(':'), GALLERY_ALBUM)
    },
    feedPictureRead = readShare?.let(::pictureReadFeed),
    dispatcher = Dispatchers.Unconfined,
)

/** An image store's feed of picture reads from a library whose read of each picture has got [share]. */
private fun pictureReadFeed(share: Double): PictureReadFeed {
    val handle =
        object : FakeAppHandle() {
            override fun feedPictureReadShare(
                source: BridgeCoverImageSource,
                slot: BridgePictureSlot,
            ) = FakeShareStream().apply { deliver(listOf(ShareChange(ByteArray(0), share))) }
        }
    return { source, slot, stream, scope, reportBug -> stream.feed(handle, source, slot, scope, reportBug) }
}

/** The gallery on the screen, reading [store], in the state [read] says core's read of the pictures is in. */
@Composable
internal fun GalleryScene(
    store: ImageStore,
    read: LiveValue<BridgeReleaseGallery?>?,
    tiles: PictureTileStore = PictureTileStore(FakeAppHandle()),
    onDismiss: () -> Unit = {},
    onFocus: (BridgeCoverKey) -> Unit = {},
) = ScreenScene {
    CompositionLocalProvider(
        LocalImageStore provides store,
        LocalErrorDisplays provides NoErrorDisplays,
        LocalPictureTileStore provides tiles,
        LocalBugReports provides BugReports(),
    ) {
        AndroidLightbox(
            releaseId = GALLERY_RELEASE,
            cover = PreviewData.imageRef(GALLERY_ALBUM),
            gallery = GalleryAccess(read = { read }, focus = onFocus),
            onDismiss = onDismiss,
        )
    }
}
