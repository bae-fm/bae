import BaeKit

/// The library's album list: a list of albums whose views also say which row
/// of their window each marked card is, and which artists' groups the
/// window's rows are in.
public final class AlbumList: PaginatedList<BridgeAlbumAppearance> {
    private let marks: AlbumCardMarks
    fileprivate let groups = AlbumWindowGroups()

    public init(
        queries: AlbumListQueries,
        onError: @escaping (any Error) -> Void
    ) {
        let marks = AlbumCardMarks()
        self.marks = marks
        super
            .init(
                queries: queries.reading(marks, groups),
                onError: onError
            )
    }

    /// The artists' groups that the rows of `delivered` are in, as the view
    /// named them with those rows. A list grouped by artist has them once
    /// its view answers.
    public var windowGroups: [BridgeAlbumGridWindowGroup] { groups.named }

    /// The card at each list position that `delivered` has a row at: the
    /// row's album and, in a list grouped by artist, the artist whose group in
    /// `windowGroups` the row is in. The answers are those of the list as it
    /// is at this call.
    public func loadedCards() -> (Int) -> BridgeAlbumCard? {
        let delivered = delivered
        let groups = windowGroups
        return { position in
            delivered?.row(at: position)
                .map { row in
                    BridgeAlbumCard(
                        albumId: row.id,
                        sectionId: bridgeAlbumGridWindowSection(
                            groups: groups,
                            position: UInt64(position)
                        )
                    )
                }
        }
    }

    /// Mark the rows of `cards` in each answer of the view: the cards whose
    /// details the album grid shows and the card it keeps on top.
    public func setMarkedCards(_ cards: [BridgeAlbumCard]) {
        marks.ask(cards)
    }

    /// Which row of `delivered` the view's last answer says `card` is, nil
    /// when the answer doesn't name the card. Observation tracks each card's
    /// mark apart.
    public func markedRow(of card: BridgeAlbumCard) -> BridgeAlbumMarkedRow? {
        marks.row(of: card)
    }

    /// As `markedRow(of:)`, for a view that draws `card` at the list position
    /// `position`, nil when it draws the card at none. The first answer that
    /// names the card draws such a view again only when it names the card
    /// anywhere else.
    public func markedRow(
        of card: BridgeAlbumCard,
        drawnAt position: Int?
    ) -> BridgeAlbumMarkedRow? {
        guard let delivered else { return nil }
        return marks.row(
            of: card,
            drawnIn: position.map { $0 - delivered.start }
        )
    }
}

#if DEBUG
    extension AlbumList {
        /// `preloadRows(rows:extra:)`, for a list grouped by artist, whose
        /// rows are in `groups`.
        public func preloadRows(
            rows: [BridgeAlbumAppearance],
            extra: LibraryListCount.Extra,
            groups: [BridgeAlbumGridWindowGroup]
        ) {
            preloadRows(rows: rows, extra: extra)
            self.groups.take(groups)
        }
    }
#endif

/// The reads of the library's album list.
public struct AlbumListQueries: Sendable {
    /// The list's reads, whose views are told the cards of `marks`, say
    /// their rows to it, and name their windows' groups to `groups`.
    public let reading:
        @MainActor @Sendable (
            _ marks: AlbumCardMarks, _ groups: AlbumWindowGroups
        ) -> BridgeListQueries<BridgeAlbumAppearance>

    public init(
        reading:
            @escaping @MainActor @Sendable (
                AlbumCardMarks, AlbumWindowGroups
            ) -> BridgeListQueries<BridgeAlbumAppearance>
    ) {
        self.reading = reading
    }
}
