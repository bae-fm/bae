import BaeKit

/// The library's album list: a list of albums whose views also say which row
/// of their window each detail card is.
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
    /// details the album grid shows.
    public func setDetailCards(_ cards: [BridgeAlbumCard]) {
        marks.ask(cards)
    }

    /// Which row of `delivered` the view's last answer says `card` is, nil
    /// when the answer doesn't name the card. Observation tracks each card's
    /// mark apart.
    public func detailRow(of card: BridgeAlbumCard) -> BridgeAlbumDetailRow? {
        marks.row(of: card)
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
