package fm.bae.app.shots

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import kotlinx.coroutines.Dispatchers
import java.io.ByteArrayOutputStream

/** The editor and viewer boards show one portrait, with a grayscale copy as the second picture. */
@Composable
internal fun Portraits(content: @Composable () -> Unit) =
    CompositionLocalProvider(
        LocalImageStore provides
            ImageStore(
                fetchLibraryImageBytes = { image, _ ->
                    val portrait = boardArtwork("Juno Vale")
                    if (image.id == "Juno Vale 2") monochrome(portrait) else portrait
                },
                fetchSourcePictureBytes = { monochrome(boardArtwork("Juno Vale")) },
                dispatcher = Dispatchers.Unconfined,
            ),
        content = content,
    )

private fun monochrome(bytes: ByteArray): ByteArray {
    val color = checkNotNull(BitmapFactory.decodeByteArray(bytes, 0, bytes.size))
    val gray = Bitmap.createBitmap(color.width, color.height, Bitmap.Config.ARGB_8888)
    val contrast = 1.1f
    val offset = 127.5f * (1f - contrast)
    val filter =
        ColorMatrix().apply {
            setSaturation(0f)
            postConcat(
                ColorMatrix(
                    floatArrayOf(
                        contrast,
                        0f,
                        0f,
                        0f,
                        offset,
                        0f,
                        contrast,
                        0f,
                        0f,
                        offset,
                        0f,
                        0f,
                        contrast,
                        0f,
                        offset,
                        0f,
                        0f,
                        0f,
                        1f,
                        0f,
                    ),
                ),
            )
        }
    val paint = Paint().apply { colorFilter = ColorMatrixColorFilter(filter) }
    Canvas(gray).drawBitmap(color, 0f, 0f, paint)
    return ByteArrayOutputStream().use { output ->
        check(gray.compress(Bitmap.CompressFormat.PNG, 100, output))
        output.toByteArray()
    }
}
