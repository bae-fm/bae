import BaeKit

@testable import bae

/// The tests open at most one card, which the grid's own initializers take
/// as a list of the cards that stand open.
extension AlbumGridCells {
    init(
        totalCount: Int,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        open: AlbumGridOpenCard?
    ) {
        self.init(
            totalCount: totalCount,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? []
        )
    }

    init(
        positions: Range<Int>,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        open: AlbumGridOpenCard?,
        sectionId: String? = nil
    ) {
        self.init(
            positions: positions,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? [],
            sectionId: sectionId
        )
    }
}
