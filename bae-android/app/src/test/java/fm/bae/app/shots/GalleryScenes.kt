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
import fm.bae.app.data.PictureTileStore
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.GalleryAccess
import fm.bae.app.ui.albumdetail.GalleryViewer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import uniffi.bae_bridge.BridgeCoverImageSource
import uniffi.bae_bridge.BridgeCoverImageType
import uniffi.bae_bridge.BridgeCoverKey
import uniffi.bae_bridge.BridgeCoverLabel
import uniffi.bae_bridge.BridgeErrorCategory
import uniffi.bae_bridge.BridgeException
import uniffi.bae_bridge.BridgeGalleryGroupKind
import uniffi.bae_bridge.BridgeGalleryNeighbours
import uniffi.bae_bridge.BridgeGallerySource
import uniffi.bae_bridge.BridgePictureName
import uniffi.bae_bridge.BridgeReleaseGallery
import uniffi.bae_bridge.BridgeReleasePicture
import uniffi.bae_bridge.BridgeReleasePictureGroup
import uniffi.bae_bridge.BridgeReleaseShown

/** The release the gallery boards draw, and whose art their pictures show. */
private const val GALLERY_ALBUM = "Low Tide Hours"
private const val GALLERY_RELEASE = "rel-1"

/** The pictures the design system's gallery draws when a board names none: the Change cover sheet's sample release. */
internal const val GALLERY_SAMPLE =
    "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;" +
        "Discogs:Front,Back,Booklet,Booklet,Booklet;" +
        "Cover Art Archive:Front,Back,Booklet,Booklet,Medium,Tray,Spine,Liner"

/**
 * A release's gallery as core hands it over for a board's `groups` (`Source:picture,picture;Other source:picture`, in
 * the order core lists them: the files, the embedded pictures, then each catalog); [cover] is the picture the release's
 * cover is and the gallery shows, as `Source:name`; [unlisted] names the catalogs whose picture list this device has
 * not stored, which wait. A catalog's picture reads through the release's own images here, as the boards draw them all.
 */
internal fun boardGallery(
    groups: String = GALLERY_SAMPLE,
    cover: String? = null,
    unlisted: Set<String> = emptySet(),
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
    val opens = cover ?: parsed.first().let { (source, names) -> "$source:${names.first()}" }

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
            selection = null,
            isCover = fileId == opens,
        )
    }

    fun type(name: String) = BridgeCoverImageType.valueOf(name.uppercase())
    val drawn = mutableListOf<BridgeReleasePictureGroup>()
    val pending = mutableListOf<String>()
    for ((source, names) in parsed) {
        val waiting = source in unlisted
        if (names.isEmpty() && waiting) {
            pending += source
            continue
        }
        val (kind, pictures) =
            when (source) {
                "Release files" -> {
                    BridgeGalleryGroupKind.ReleaseFiles to
                        names.map { picture(source, it, BridgePictureName.File(it), BridgeCoverKey.File("$source:$it")) }
                }

                "Embedded" -> {
                    BridgeGalleryGroupKind.Embedded to
                        names.map {
                            picture(source, it, BridgePictureName.Embedded(type(it), 1u), BridgeCoverKey.Embedded("$source:$it"))
                        }
                }

                else -> {
                    BridgeGalleryGroupKind.Catalog(source) to
                        names.mapIndexed { index, name ->
                            val label = BridgeCoverLabel.Gallery(null, index.toUInt() + 1u, listOf(type(name)), "")
                            picture(source, name, BridgePictureName.Catalog(source, label), BridgeCoverKey.Remote("$source:$index:$name"))
                        }
                }
            }
        drawn += BridgeReleasePictureGroup(kind, pictures.size.toUInt(), waiting, pictures)
    }
    val flat = drawn.flatMap { group -> group.pictures.map { group.kind to it } }
    val at = flat.indexOfFirst { it.second.isCover }.coerceAtLeast(0)
    val (group, picture) = flat[at]
    val waiting = pending.isNotEmpty() || drawn.any { it.waiting }
    return BridgeReleaseGallery(
        groups = drawn,
        pending = pending,
        catalogLinked = true,
        waiting = waiting,
        cover = picture.key,
        showsStrip = flat.size > 1 || waiting,
        shown =
            BridgeReleaseShown(
                picture = picture,
                group = group,
                position = at.toUInt(),
                total = flat.size.toUInt(),
                neighbours =
                    if (flat.size > 1) {
                        BridgeGalleryNeighbours(
                            previous = flat[(at + flat.size - 1) % flat.size].second.key,
                            next = flat[(at + 1) % flat.size].second.key,
                        )
                    } else {
                        null
                    },
            ),
    )
}

/**
 * A store that draws each picture of a board's gallery as the board does: the art of [GALLERY_ALBUM], its own back,
 * disc or booklet for a scan. A picture named `Source:name` in [never] or in a source of [downloading], but the
 * one the gallery [opens] on, never arrives; one in [failing] fails with core's error, and one in [unreadable] arrives
 * as bytes this phone cannot decode.
 */
internal fun galleryStore(
    opens: String,
    downloading: Set<String> = emptySet(),
    never: Set<String> = emptySet(),
    failing: Set<String> = emptySet(),
    unreadable: Set<String> = emptySet(),
) = ImageStore(
    fetchReleaseImageBytes = { _, source, _ ->
        val picture = (source as BridgeGallerySource.ReleaseFile).fileId
        if (picture in never || (picture != opens && picture.substringBefore(':') in downloading)) awaitCancellation()
        if (picture in failing) throw BridgeException.Diagnostic(BridgeErrorCategory.Network, "dns error")
        if (picture in unreadable) byteArrayOf(1, 2, 3) else boardScan(picture.substringAfter(':'), GALLERY_ALBUM)
    },
    dispatcher = Dispatchers.Unconfined,
)

/** The catalog key of an image type, as core's `bridgeCoverImageTypeKey` gives it: a shot cannot make a native call. */
internal fun lowercaseTypeKey(type: BridgeCoverImageType) = "core.cover.image_type.${type.name.lowercase()}"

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
        GalleryViewer(
            releaseId = GALLERY_RELEASE,
            title = GALLERY_ALBUM,
            cover = PreviewData.imageRef(GALLERY_ALBUM),
            gallery = GalleryAccess(read = { read }, focus = onFocus),
            onDismiss = onDismiss,
            typeKey = ::lowercaseTypeKey,
        )
    }
}
