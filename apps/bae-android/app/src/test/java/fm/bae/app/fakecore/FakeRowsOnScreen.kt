package fm.bae.app.fakecore

import uniffi.bae_bridge_shared.BridgeRowsOnScreen

/**
 * The rows on screen as a fake view has them: those the app reported last, moved with the row the screen keeps on top
 * as that row moves in the list, as core does.
 */
internal class FakeRowsOnScreen(
    opened: IntRange,
) {
    var positions = opened
        private set

    /** The id of the row the screen keeps on top, with the position it has it at; null while it keeps none. */
    private var kept: Pair<String, Int>? = null

    /** The id of the row the screen keeps on top, which core follows; null while it keeps none. */
    val keptId: String? get() = kept?.first

    /** The app reports [rows], where [idAt] gives the id of the row at a position. */
    fun report(
        rows: BridgeRowsOnScreen,
        idAt: (Int) -> String?,
    ) {
        positions = rows.first.toInt()..rows.last.toInt()
        kept = if (rows.keepsTopRow) idAt(positions.first)?.let { it to positions.first } else null
    }

    /**
     * Move the rows on screen with the kept row, where [positionOf] gives the position of the row with an id; returns
     * how many rows further down that row is now.
     */
    fun follow(positionOf: (String) -> Int?): Int {
        val (id, at) = kept ?: return 0
        val now = positionOf(id) ?: return 0
        positions = (positions.first + now - at)..(positions.last + now - at)
        kept = id to now
        return now - at
    }
}
