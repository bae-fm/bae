package fm.bae.app.ui.albumdetail

import android.content.Context
import android.icu.text.ListFormatter
import fm.bae.app.BugReports
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ImageContent
import uniffi.bae_bridge.BridgeCoverImageSource
import uniffi.bae_bridge.BridgeCoverImageType
import uniffi.bae_bridge.BridgeCoverKey
import uniffi.bae_bridge.BridgeCoverLabel
import uniffi.bae_bridge.BridgeGalleryGroupKind
import uniffi.bae_bridge.BridgePictureName
import uniffi.bae_bridge.BridgeReleaseGallery
import uniffi.bae_bridge.BridgeReleasePicture

/** One picture the gallery draws: [key] identifies it among the gallery's pictures, [name] says what it shows, and
 *  [content] says where its bytes come from, none when it has none to draw. */
internal class GalleryPicture(
    val key: BridgeCoverKey,
    val name: String,
    val content: ImageContent?,
)

/** One source's pictures under its [name], then a spinner while core waits for the rest of them. */
internal class GalleryGroup(
    val name: String,
    val pictures: List<GalleryPicture>,
    val waiting: Boolean,
)

/** The gallery's groups, worded for this app, and their pictures in the order the person swipes through them. */
internal class GalleryPictures(
    val groups: List<GalleryGroup>,
) {
    val pictures: List<GalleryPicture> = groups.flatMap { it.pictures }
}

/**
 * [gallery], which core hands to a phone with its groups chosen and counted: each group's name and each picture's
 * name in the app's language, and the groups core waits for named with their spinner after the others.
 */
internal fun Context.galleryPictures(
    gallery: BridgeReleaseGallery,
    typeKey: (BridgeCoverImageType) -> String,
    bugs: BugReports,
): GalleryPictures {
    val groups =
        gallery.groups.map { group ->
            GalleryGroup(
                name = groupName(group.kind),
                pictures = group.pictures.map { picture(it, typeKey, bugs) },
                waiting = group.waiting,
            )
        } + gallery.pending.map { GalleryGroup(name = it, pictures = emptyList(), waiting = true) }
    return GalleryPictures(groups)
}

private fun Context.picture(
    picture: BridgeReleasePicture,
    typeKey: (BridgeCoverImageType) -> String,
    bugs: BugReports,
): GalleryPicture {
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
    return GalleryPicture(picture.key, pictureNameText(picture.name, typeKey), content)
}

private fun Context.groupName(kind: BridgeGalleryGroupKind): String =
    when (kind) {
        BridgeGalleryGroupKind.Cover -> coreString("core.gallery.cover")
        BridgeGalleryGroupKind.ReleaseFiles -> getString(R.string.gallery_group_your_files)
        BridgeGalleryGroupKind.Embedded -> getString(R.string.gallery_group_embedded)
        is BridgeGalleryGroupKind.Catalog -> kind.sourceName
    }

/** What a picture shows, in the app's language: the cover, an image file by its filename, an embedded picture or a
 *  catalog's by its type. The group above it names the source, so no name carries one. */
internal fun Context.pictureNameText(
    name: BridgePictureName,
    typeKey: (BridgeCoverImageType) -> String,
): String =
    when (name) {
        BridgePictureName.Cover -> coreString("core.gallery.cover")
        is BridgePictureName.File -> name.name
        is BridgePictureName.Embedded -> coreString(typeKey(name.pictureType))
        is BridgePictureName.Catalog -> catalogLabelText(name.label, typeKey)
    }

/** A catalog picture by what it shows: its types, else its comment, else "Other". The group above it names the
 *  catalog. */
private fun Context.catalogLabelText(
    label: BridgeCoverLabel,
    typeKey: (BridgeCoverImageType) -> String,
): String =
    when (label) {
        is BridgeCoverLabel.Lead -> {
            coreString(typeKey(label.pictureType))
        }

        is BridgeCoverLabel.Gallery -> {
            when {
                label.types.isNotEmpty() -> {
                    ListFormatter.getInstance().format(label.types.map { coreString(typeKey(it)) })
                }

                label.comment.isNotEmpty() -> {
                    label.comment
                }

                else -> {
                    coreString(typeKey(BridgeCoverImageType.OTHER))
                }
            }
        }
    }
