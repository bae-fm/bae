package fm.bae.app.ui.components

import android.content.Context
import android.net.Uri
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.IOException

/** The bytes of the image the person picked with the system's photo picker, read off the main thread. */
internal suspend fun readPickedImage(
    context: Context,
    uri: Uri,
): ByteArray =
    withContext(Dispatchers.IO) {
        val stream = context.contentResolver.openInputStream(uri) ?: throw IOException("no file opens for $uri")
        stream.use { it.readBytes() }
    }
