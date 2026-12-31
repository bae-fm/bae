package fm.bae.app.ui.albumpage

import android.content.Context
import fm.bae.app.BugReports
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ImageContent
import uniffi.bae_bridge_albums.BridgePictureName
import uniffi.bae_bridge_albums.BridgeReleaseGallery
import uniffi.bae_bridge_albums.BridgeReleasePicture
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeCoverKey
import uniffi.bae_bridge_shared.BridgeGalleryGroupKind
import uniffi.bae_bridge_shared.bridgeCoverImageTypeKey

/** One picture the gallery draws: [key] identifies it among the gallery's pictures, [name] is its caption, which says
 *  what it shows, and [content] says where its bytes come from, none when it has none to draw. */
class GalleryPicture<Key : Any>(
    val key: Key,
    val name: String,
    val content: ImageContent?,
)

/** One source's pictures under its [name]; none while it is [waiting] for the source's answer. */
class GalleryGroup<Key : Any>(
    val name: String,
    val pictures: List<GalleryPicture<Key>>,
    val waiting: Boolean = false,
)

/** The gallery's groups, worded for this app, and their pictures in the order the person swipes through them. */
class GalleryPictures<Key : Any>(
    val groups: List<GalleryGroup<Key>>,
) {
    val pictures: List<GalleryPicture<Key>> = groups.flatMap { it.pictures }
}

/**
 * [gallery], which core hands to a phone with its groups chosen and counted: each group's name and each picture's
 * name in the app's language.
 */
fun Context.galleryPictures(
    gallery: BridgeReleaseGallery,
    bugs: BugReports,
): GalleryPictures<BridgeCoverKey> {
    val groups =
        gallery.groups.map { group ->
            GalleryGroup(
                name = groupName(group.kind),
                pictures = group.pictures.map { picture(it, bugs) },
            )
        }
    return GalleryPictures(groups)
}

private fun Context.picture(
    picture: BridgeReleasePicture,
    bugs: BugReports,
): GalleryPicture<BridgeCoverKey> {
    // A phone downloads no catalog picture, so core gives it release images only: another is core's bug, which is
    // reported, and the picture stays in its place with no bytes, drawn as a picture that failed to load.
    val image = picture.image as? BridgeCoverImageSource.ReleaseImage
    if (image == null) {
        bugs.report(
            "draw a phone's gallery",
            IllegalStateException("a phone's gallery has a picture that is no release image: ${picture.image}"),
        )
    }
    val content = image?.let { ImageContent.ReleaseImage(it.releaseId, it.source) }
    return GalleryPicture(picture.key, pictureNameText(picture.name), content)
}

private fun Context.groupName(kind: BridgeGalleryGroupKind): String =
    when (kind) {
        BridgeGalleryGroupKind.COVER -> {
            coreString("core.gallery.cover")
        }

        BridgeGalleryGroupKind.RELEASE_FILES -> {
            getString(R.string.gallery_group_your_files)
        }

        BridgeGalleryGroupKind.EMBEDDED -> {
            getString(R.string.gallery_group_embedded)
        }
    }

/** What a picture shows, in the app's language: the cover, an image file by its filename or an embedded picture by
 *  its type. The group above it names the source, so no name carries one. */
internal fun Context.pictureNameText(name: BridgePictureName): String =
    when (name) {
        BridgePictureName.Cover -> coreString("core.gallery.cover")
        is BridgePictureName.File -> name.name
        is BridgePictureName.Embedded -> coreString(bridgeCoverImageTypeKey(name.pictureType))
    }
