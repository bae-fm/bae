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

/** The person boards show one portrait: the second kept picture and each source's pictures draw it in the design system's looks. */
@Composable
internal fun Portraits(content: @Composable () -> Unit) =
    CompositionLocalProvider(
        LocalImageStore provides
            ImageStore(
                fetchLibraryImageBytes = { image, _ ->
                    val portrait = boardArtwork("Juno Vale")
                    if (image.id == "Juno Vale 2") looked(portrait, 2) else portrait
                },
                fetchSourcePictureBytes = { address ->
                    looked(boardArtwork("Juno Vale"), address.substringAfterLast('/').substringBefore('.').toInt())
                },
                dispatcher = Dispatchers.Unconfined,
            ),
        content = content,
    )

/**
 * The portrait in the design system's look [look] (`bae-picvar-N`): grayscale with contrast for 2, a sepia tint for 3,
 * mirrored and darker for 4, and so on. Look 1 is the portrait as it is.
 */
private fun looked(
    bytes: ByteArray,
    look: Int,
): ByteArray {
    val color = checkNotNull(BitmapFactory.decodeByteArray(bytes, 0, bytes.size))
    val filter =
        ColorMatrix().apply {
            when (look) {
                2 -> postConcat(gray(1f)).also { postConcat(contrast(1.1f)) }
                3 -> postConcat(sepia(0.35f))
                4 -> postConcat(brightness(0.85f))
                5 -> postConcat(gray(1f)).also { postConcat(brightness(0.8f)) }.also { postConcat(contrast(1.3f)) }
                6 -> postConcat(saturation(1.4f))
                7 -> postConcat(sepia(0.7f))
                8 -> postConcat(gray(0.6f))
                9 -> postConcat(hueRotate(-20f)).also { postConcat(saturation(1.2f)) }.also { postConcat(brightness(1.05f)) }
            }
        }
    val filtered = color.filtered(filter, mirror = look == 4 || look == 8)
    // CSS clips the sepia output to the colour channel range before applying contrast.
    val result = if (look == 7) filtered.filtered(contrast(0.9f)) else filtered
    return ByteArrayOutputStream().use { output ->
        check(result.compress(Bitmap.CompressFormat.PNG, 100, output))
        output.toByteArray()
    }
}

private fun Bitmap.filtered(
    filter: ColorMatrix,
    mirror: Boolean = false,
): Bitmap {
    val result = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    val canvas = Canvas(result)
    if (mirror) canvas.scale(-1f, 1f, width / 2f, 0f)
    canvas.drawBitmap(this, 0f, 0f, Paint().apply { colorFilter = ColorMatrixColorFilter(filter) })
    return result
}

private fun gray(amount: Float) = ColorMatrix().apply { setSaturation(1f - amount) }

private fun saturation(amount: Float) = ColorMatrix().apply { setSaturation(amount) }

private fun brightness(amount: Float) = ColorMatrix().apply { setScale(amount, amount, amount, 1f) }

private fun contrast(amount: Float): ColorMatrix {
    val offset = 127.5f * (1f - amount)
    return ColorMatrix(floatArrayOf(amount, 0f, 0f, 0f, offset, 0f, amount, 0f, 0f, offset, 0f, 0f, amount, 0f, offset, 0f, 0f, 0f, 1f, 0f))
}

/** The CSS `sepia(amount)` filter's matrix. */
private fun sepia(amount: Float): ColorMatrix {
    val a = amount
    return ColorMatrix(
        floatArrayOf(
            1f - 0.607f * a,
            0.769f * a,
            0.189f * a,
            0f,
            0f,
            0.349f * a,
            1f - 0.314f * a,
            0.168f * a,
            0f,
            0f,
            0.272f * a,
            0.534f * a,
            1f - 0.869f * a,
            0f,
            0f,
            0f,
            0f,
            0f,
            1f,
            0f,
        ),
    )
}

/** The CSS `hue-rotate(degrees)` filter's matrix. */
private fun hueRotate(degrees: Float): ColorMatrix {
    val r = Math.toRadians(degrees.toDouble())
    val c = Math.cos(r).toFloat()
    val s = Math.sin(r).toFloat()
    return ColorMatrix(
        floatArrayOf(
            0.213f + c * 0.787f - s * 0.213f,
            0.715f - c * 0.715f - s * 0.715f,
            0.072f - c * 0.072f + s * 0.928f,
            0f,
            0f,
            0.213f - c * 0.213f + s * 0.143f,
            0.715f + c * 0.285f + s * 0.140f,
            0.072f - c * 0.072f - s * 0.283f,
            0f,
            0f,
            0.213f - c * 0.213f - s * 0.787f,
            0.715f - c * 0.715f + s * 0.715f,
            0.072f + c * 0.928f + s * 0.072f,
            0f,
            0f,
            0f,
            0f,
            0f,
            1f,
            0f,
        ),
    )
}
