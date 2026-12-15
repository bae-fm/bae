package fm.bae.app.ui.components

import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import java.util.Random
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.tan

/**
 * A QR code on a Mac's screen as a phone's rear camera frames it: the code
 * drawn the way the macOS app draws it, at its size on a laptop screen, seen
 * from [distanceCm] at [tiltDegrees], blurred and noisy as a camera frame is.
 */
internal class MacQrScene(
    private val display: MacQrDisplay,
    private val distanceCm: Double,
    private val tiltDegrees: Double,
) {
    /** The luma plane of a [width]x[height] frame whose rows are [rowStride] bytes apart. */
    fun luma(
        text: String,
        width: Int,
        height: Int,
        rowStride: Int,
    ): ByteArray {
        val modules = display.modules(text)
        val pixelsPerCm = width / (2 * distanceCm * tan(Math.toRadians(CAMERA_LONG_SIDE_FOV_DEGREES / 2)))
        val sidePixels = display.sidePoints / SCREEN_POINTS_PER_INCH * CM_PER_INCH * pixelsPerCm
        val pixelsPerModule = sidePixels / modules.size
        val tilt = Math.toRadians(tiltDegrees)
        // Only the pixels the code and its blur reach differ from the window
        // around it, so the rest of the frame is not rendered.
        val reach = ceil(sidePixels / 2 * (cos(tilt) + sin(tilt))).toInt() + BLUR_RADIUS + 1
        val left = maxOf(0, width / 2 - reach)
        val top = maxOf(0, height / 2 - reach)
        val patchWidth = minOf(width, width / 2 + reach) - left
        val patchHeight = minOf(height, height / 2 + reach) - top
        val image = FloatArray(patchWidth * patchHeight)
        for (y in top until top + patchHeight) {
            for (x in left until left + patchWidth) {
                var sum = 0f
                for (sample in 0 until SUBSAMPLES * SUBSAMPLES) {
                    // Offset from the frame's centre, turned into the code's own axes.
                    val dx = x + (sample % SUBSAMPLES + 0.5) / SUBSAMPLES - width / 2.0
                    val dy = y + (sample / SUBSAMPLES + 0.5) / SUBSAMPLES - height / 2.0
                    val u = (cos(tilt) * dx + sin(tilt) * dy) / pixelsPerModule + modules.size / 2.0
                    val v = (-sin(tilt) * dx + cos(tilt) * dy) / pixelsPerModule + modules.size / 2.0
                    val inside = u >= 0 && v >= 0 && u < modules.size && v < modules.size
                    sum +=
                        when {
                            !inside -> DARK_MODE_WINDOW
                            modules[v.toInt()][u.toInt()] -> SCREEN_BLACK
                            else -> SCREEN_WHITE
                        }
                }
                image[(y - top) * patchWidth + (x - left)] = sum / (SUBSAMPLES * SUBSAMPLES)
            }
        }
        val blurred = blur(image, patchWidth, patchHeight)
        val noise = Random(NOISE_SEED)
        val luma = ByteArray(rowStride * height)
        for (y in 0 until height) {
            for (x in 0 until width) {
                val px = x - left
                val py = y - top
                val inPatch = px in 0 until patchWidth && py in 0 until patchHeight
                val screen = if (inPatch) blurred[py * patchWidth + px] else DARK_MODE_WINDOW
                val value = screen + noise.nextInt(2 * NOISE + 1) - NOISE
                luma[y * rowStride + x] = value.roundToInt().coerceIn(0, MAX_LUMA).toByte()
            }
        }
        return luma
    }

    private fun blur(
        image: FloatArray,
        width: Int,
        height: Int,
    ): FloatArray {
        val kernel =
            FloatArray(2 * BLUR_RADIUS + 1) { i ->
                val d = (i - BLUR_RADIUS).toDouble()
                exp(-d * d / (2 * BLUR_SIGMA * BLUR_SIGMA)).toFloat()
            }
        val total = kernel.sum()
        val across = FloatArray(width * height)
        for (y in 0 until height) {
            for (x in 0 until width) {
                var sum = 0f
                for (i in kernel.indices) sum += kernel[i] * image[y * width + (x + i - BLUR_RADIUS).coerceIn(0, width - 1)]
                across[y * width + x] = sum / total
            }
        }
        val down = FloatArray(width * height)
        for (y in 0 until height) {
            for (x in 0 until width) {
                var sum = 0f
                for (i in kernel.indices) sum += kernel[i] * across[(y + i - BLUR_RADIUS).coerceIn(0, height - 1) * width + x]
                down[y * width + x] = sum / total
            }
        }
        return down
    }

    private companion object {
        /** A 14-inch MacBook Pro at its default scaled resolution. */
        const val SCREEN_POINTS_PER_INCH = 127.0
        const val CM_PER_INCH = 2.54

        /** A phone main camera of about 26 mm equivalent focal length, across the frame's long side. */
        const val CAMERA_LONG_SIDE_FOV_DEGREES = 67.0

        // Camera luma of the screen's black and white, and of a dark-mode
        // window around the code.
        const val SCREEN_BLACK = 35f
        const val SCREEN_WHITE = 215f
        const val DARK_MODE_WINDOW = 50f
        const val MAX_LUMA = 255

        const val SUBSAMPLES = 2
        const val BLUR_SIGMA = 0.9
        const val BLUR_RADIUS = 3
        const val NOISE = 6
        const val NOISE_SEED = 3L
    }
}

/** How the macOS app draws a code: its side on screen, quiet zone and error correction. */
internal data class MacQrDisplay(
    val sidePoints: Double,
    val quietZoneModules: Int,
    val correction: ErrorCorrectionLevel,
) {
    /**
     * The code's modules with its quiet zone, dark as true. ZXing's compact
     * encoding mixes alphanumeric and byte segments as Core Image's generator
     * does, so it reaches the same QR version.
     */
    fun modules(text: String): Array<BooleanArray> {
        val symbol = Encoder.encode(text, correction, mapOf(EncodeHintType.QR_COMPACT to true)).matrix
        val side = symbol.width + 2 * quietZoneModules
        return Array(side) { y ->
            BooleanArray(side) { x ->
                val mx = x - quietZoneModules
                val my = y - quietZoneModules
                mx in 0 until symbol.width && my in 0 until symbol.height && symbol[mx, my] == 1.toByte()
            }
        }
    }
}

/**
 * Codes as dense as bae shows, from synthetic data: coven's frame layout with
 * random bytes, base32 encoded with its prefix, for an S3 location detected
 * at setup, which carries its full settings, and the member's S3 key.
 */
internal object DenseCodes {
    private const val BASE32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

    // Frame prefix (kind, format version, length), store id and the trailing CRC-32C.
    private const val FRAME_BYTES = 7 + 16 + 4

    // Member id, member keys' length and keys, storage length.
    private const val RESTORE_MATERIAL_BYTES = 16 + 4 + 69 + 4

    // Store name ("Home library") and length, inviter ("Robin") and length,
    // kind, expiry, invite id, member id, invite secret, initial key id,
    // inviting writer, read-through slot, storage length (coven format.md,
    // kind 11).
    private const val INVITE_MATERIAL_BYTES = 4 + 12 + 4 + 5 + 1 + 8 + 16 + 16 + 32 + 16 + 8 + 8 + 4

    // The location as coven packs it (coven format.md D13): the S3 tag, bucket
    // "music-library", region "us-east-1", endpoint "http://192.168.1.20:9000/",
    // custom settings in two bytes, and the bucket's root as base prefix.
    private const val LOCATION_BYTES = 1 + (4 + 13) + (4 + 9) + (1 + 4 + 25) + (1 + 1 + 2) + 4

    // An access key id of 32 characters and a secret of 64, each with its length.
    private const val KEY_BYTES = 4 + 32 + 4 + 64

    /** A restore code holding this device's S3 key, as the Add Device QR shows it. */
    fun restoreCodeWithKey(random: Random): String =
        "CVR1-" + base32(random, FRAME_BYTES + RESTORE_MATERIAL_BYTES + LOCATION_BYTES + 1 + KEY_BYTES)

    /** An invite carrying the invited person's S3 key. */
    fun inviteWithKey(random: Random): String = "CVI1-" + base32(random, FRAME_BYTES + INVITE_MATERIAL_BYTES + LOCATION_BYTES + KEY_BYTES)

    private fun base32(
        random: Random,
        bytes: Int,
    ) = String(CharArray((bytes * 8 + 4) / 5) { BASE32[random.nextInt(BASE32.length)] })
}
