import BaeKit

/// The library's album list: a list of albums whose views also say which row
/// of their window each marked card is.
public final class AlbumList: PaginatedList<BridgeAlbumAppearance> {
    private let marks: AlbumCardMarks

    public init(
        queries: AlbumListQueries,
        onError: @escaping (any Error) -> Void
    ) {
        let marks = AlbumCardMarks()
        self.marks = marks
        super.init(queries: queries.marking(marks), onError: onError)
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

/// The reads of the library's album list.
public struct AlbumListQueries: Sendable {
    /// The list's reads, whose views are told the cards of `marks` and say
    /// their rows to it.
    public let marking:
        @MainActor @Sendable (_ marks: AlbumCardMarks) -> BridgeListQueries<
            BridgeAlbumAppearance
        >

    public init(
        marking:
            @escaping @MainActor @Sendable (AlbumCardMarks) ->
            BridgeListQueries<BridgeAlbumAppearance>
    ) {
        self.marking = marking
    }
}
