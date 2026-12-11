import BaeKit

@testable import AlbumGrid

extension AlbumGridLayout {
    /// The layout of a list with these sections, flat when there are none,
    /// with its shape worked out for this layout alone.
    init(
        totalCount: Int,
        sections: [BridgeLibraryBrowseSection],
        everyCardShowsArtistLine: Bool,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        opens: [AlbumGridOpenCard]
    ) {
        self.init(
            shape: AlbumGridShape(
                totalCount: totalCount,
                grouping: sections.isEmpty
                    ? .flat(everyCardShowsArtistLine: everyCardShowsArtistLine)
                    : .byArtist(sections),
                columnCount: columnCount
            ),
            idAt: idAt,
            opens: opens
        )
    }

    /// The tests open at most one card, which the grid's own initializers
    /// take as a list of the cards that stand open.
    init(
        totalCount: Int,
        sections: [BridgeLibraryBrowseSection],
        everyCardShowsArtistLine: Bool,
        columnCount: Int,
        idAt: @escaping (Int) -> String?,
        open: AlbumGridOpenCard?
    ) {
        self.init(
            totalCount: totalCount,
            sections: sections,
            everyCardShowsArtistLine: everyCardShowsArtistLine,
            columnCount: columnCount,
            idAt: idAt,
            opens: open.map { [$0] } ?? []
        )
    }
}
