package fm.bae.app.ui.components

import android.content.Context
import android.net.Uri
import androidx.compose.runtime.staticCompositionLocalOf
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.IOException

val LocalPickedImageDispatcher = staticCompositionLocalOf<CoroutineDispatcher> { Dispatchers.IO }

/** The bytes of the image the person picked with the system's photo picker, read off the main thread. */
suspend fun readPickedImage(
    context: Context,
    uri: Uri,
    dispatcher: CoroutineDispatcher,
): ByteArray =
    withContext(dispatcher) {
        val stream = context.contentResolver.openInputStream(uri) ?: throw IOException("no file opens for $uri")
        stream.use { it.readBytes() }
    }
