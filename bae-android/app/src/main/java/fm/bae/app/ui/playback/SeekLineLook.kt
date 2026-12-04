package fm.bae.app.ui.playback

import kotlin.math.ceil
import kotlin.math.floor

/** The two ways a line with a position is drawn. */
enum class SeekLineLook {
    /** The bar's: a 4 dp line under the held parts, with a round 14 dp thumb on it. */
    BAR,

    /** The full player's: a 16 dp line cut by a 4 x 44 dp upright thumb, with an end dot and no held parts. */
    LARGE,
    ;

    /** How tall the thumb is, which stands out past the line. */
    val thumbHeightDp: Float
        get() =
            when (this) {
                BAR -> BAR_THUMB_DP
                LARGE -> LARGE_THUMB_HEIGHT_DP
            }

    /** How tall the row is that the design draws, which the line sits centred in. */
    val rowHeightDp: Float
        get() =
            when (this) {
                BAR -> BAR_ROW_DP
                LARGE -> LARGE_LINE_DP
            }

    /** How tall the line itself is, which the design draws as the bar's track. */
    val lineHeightDp: Float
        get() =
            when (this) {
                BAR -> BAR_LINE_DP
                LARGE -> LARGE_LINE_DP
            }

    /**
     * How far below the middle of its row the line sits: the board's browser puts it on a whole dp, so a half dp of
     * spare room goes above it.
     */
    val lineDropDp: Float
        get() {
            val spare = (rowHeightDp - lineHeightDp) * HALF
            return floor(spare + HALF) - spare
        }

    /** How tall the line's view is: Android's 48 dp touch target, or the thumb when that is taller. */
    val touchHeightDp: Float
        get() = maxOf(MIN_TOUCH_DP, thumbHeightDp)

    /** How wide the thumb is. */
    val thumbWidthDp: Float
        get() =
            when (this) {
                BAR -> BAR_THUMB_DP
                LARGE -> LARGE_THUMB_WIDTH_DP
            }

    /** How far the thumb reaches past either side of the position it marks, so a view pads its line by it. */
    val thumbHalfWidthDp: Float
        get() = thumbWidthDp / 2f

    /** [thumbHalfWidthDp] in whole pixels at [density], rounded up: the padding a view gives its line. */
    fun thumbHalfPx(density: Float): Int = ceil(thumbHalfWidthDp * density).toInt()

    companion object {
        const val BAR_THUMB_DP = 14f

        /** The bar's row is as tall as its time labels' line; the thumb stands out past it. */
        const val BAR_ROW_DP = 13f
        const val LARGE_THUMB_WIDTH_DP = 4f
        const val LARGE_THUMB_HEIGHT_DP = 44f
        const val LARGE_LINE_DP = 16f
        private const val MIN_TOUCH_DP = 48f
    }
}

private const val BAR_LINE_DP = 4f

private const val HALF = 0.5f
