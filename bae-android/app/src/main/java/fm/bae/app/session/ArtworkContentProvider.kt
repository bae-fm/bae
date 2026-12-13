package fm.bae.app.session

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import fm.bae.app.BaeLogger
import fm.bae.app.data.ImageContent
import fm.bae.app.playback.coverImageOf
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.runBlocking
import uniffi.bae_bridge_shared.BridgeImageRef
import kotlin.concurrent.thread

private const val TAG = "bae.ArtworkContentProvider"
private val logger = BaeLogger(TAG)

/**
 * Serves release/composer/work cover bytes to media-browse clients (Android
 * Auto, Bluetooth head units) over a `content://` URI. The browse tree tags
 * each item's artwork with a URI ([fm.bae.app.playback.coverUri]) and the controller fetches the
 * bytes lazily, so cover bytes never ride inline in the browse payload across
 * Binder (where a page of covers would blow the transaction size limit). The
 * provider isn't exported: a controller in another app reads these URIs
 * through the read grant [fm.bae.app.playback.ArtworkReadGrants] gives its package on the
 * [fm.bae.app.playback.coversUri] prefix while it is connected. The now-playing track's cover is
 * tagged the same way ([fm.bae.app.playback.BaeCorePlayer]), and the session's bitmap loader reads
 * it from here, in this process, for the notification and lock screen.
 *
 * The bytes come from the same open library the rest of the app reads, through
 * [fm.bae.app.data.ImageStore] — so there is one image-loading path, not a
 * parallel one, and a head unit re-requesting a cover it already showed is served
 * from the store's byte cache instead of crossing the bridge again.
 */
class ArtworkContentProvider : ContentProvider() {
    override fun onCreate(): Boolean = true

    override fun getType(uri: Uri): String = "image/*"

    override fun openFile(
        uri: Uri,
        mode: String,
    ): ParcelFileDescriptor? {
        val image = coverImageOf(uri)
        val session = AppSessionHolder.currentSession()
        return when {
            image == null -> {
                logger.warning("artwork request with no image reference: $uri")
                null
            }

            session == null -> {
                logger.debug("artwork request ${image.id} with no open library; no bytes")
                null
            }

            else -> {
                pipeFor(image, session)
            }
        }
    }

    /** The pipe a browse client reads [image]'s bytes from, or null when the
     *  open library has no bytes for it. */
    private fun pipeFor(
        image: BridgeImageRef,
        session: OpenLibrary,
    ): ParcelFileDescriptor? {
        val bytes = readCoverBytes(image, session)
        if (bytes == null) {
            logger.debug("no artwork bytes for cover ${image.id}")
            return null
        }
        return pipeOf(bytes, image.id)
    }

    /** Read [image]'s bytes from the open library, or null on failure (a
     *  cancellation propagates so the caller's read is cancelled, not swallowed). */
    private fun readCoverBytes(
        image: BridgeImageRef,
        session: OpenLibrary,
    ): ByteArray? =
        try {
            runBlocking { session.imageStore.imageBytes(ImageContent.LibraryImage(image)) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            logger.error("failed to load artwork bytes for ${image.id}", e)
            null
        }

    /** Stream [bytes] through a pipe so the client reads them without the bytes
     *  crossing the Binder transaction. */
    private fun pipeOf(
        bytes: ByteArray,
        coverId: String,
    ): ParcelFileDescriptor {
        val pipe = ParcelFileDescriptor.createPipe()
        thread(name = "artwork-$coverId") {
            try {
                ParcelFileDescriptor.AutoCloseOutputStream(pipe[1]).use { it.write(bytes) }
            } catch (e: Exception) {
                logger.warning("artwork stream for $coverId interrupted", e)
            }
        }
        return pipe[0]
    }

    // A read-only byte source: the query/mutation surface is unused.
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = null

    override fun insert(
        uri: Uri,
        values: ContentValues?,
    ): Uri? = null

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0

    override fun delete(
        uri: Uri,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}
