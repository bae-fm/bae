package fm.bae.app.playback

import android.content.Context
import android.net.Uri
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType

private const val AUTHORITY_SUFFIX = ".artwork"
private const val COVER_PATH = "cover"

/** What a cover URI's path holds: the [COVER_PATH] marker, then the image
 *  reference's kind, subject id, and content version. */
private const val COVER_PATH_SEGMENTS = 4

/** The `content://` URI a browse client reads [image]'s bytes from, which the
 *  app's artwork provider serves. The
 *  whole reference rides in the path — kind, subject id, and content
 *  version — so a replaced cover yields a different URI and the client
 *  re-reads instead of showing its cached art. The authority carries the
 *  app's own package (distinct across the full and baeium editions),
 *  matching the manifest's `${applicationId}`. */
fun coverUri(
    context: Context,
    image: BridgeImageRef,
): Uri =
    coversUri(context)
        .buildUpon()
        .appendPath(image.imageType.name)
        .appendPath(image.id)
        .appendPath(image.version)
        .build()

/** The path every [coverUri] URI starts with: a read grant on it as a
 *  prefix lets a controller read every cover. */
fun coversUri(context: Context): Uri =
    Uri
        .Builder()
        .scheme("content")
        .authority(context.packageName + AUTHORITY_SUFFIX)
        .appendPath(COVER_PATH)
        .build()

/** The image reference a [coverUri] URI names, or null when the path isn't
 *  one [coverUri] minted. */
fun coverImageOf(uri: Uri): BridgeImageRef? {
    val segments = uri.pathSegments
    if (segments.size != COVER_PATH_SEGMENTS || segments[0] != COVER_PATH) {
        return null
    }
    val (typeName, id, version) = segments.drop(1)
    return BridgeLibraryImageType.entries
        .firstOrNull { it.name == typeName }
        ?.let { BridgeImageRef(id = id, version = version, imageType = it) }
}
