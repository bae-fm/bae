package fm.bae.app.fakecore

/** Where a fake places a list's window: [limit] rows from the row at [start]. */
internal class FakeWindow(
    val start: Int,
    val limit: Int,
) {
    /** The window's rows out of [rows], the list it was placed over: fewer than [limit] at the list's end. */
    fun <Row> of(rows: List<Row>): List<Row> = rows.subList(start, minOf(start + limit, rows.size))
}

/**
 * The window core places over a list of [size] rows for the rows [shown] on screen: those rows and a screen of rows on
 * each side of them. A window that would start past the list's end starts at its last row.
 */
internal fun fakeWindow(
    shown: IntRange,
    size: Int,
): FakeWindow {
    val screen = shown.last - shown.first + 1
    val start = (shown.first - screen).coerceIn(0, maxOf(0, size - 1))
    return FakeWindow(start, 3 * screen)
}
