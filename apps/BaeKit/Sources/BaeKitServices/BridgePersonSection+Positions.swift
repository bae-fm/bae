import BaeKit
import Foundation

extension BridgePersonSection {
    /// How many positions a person's page lays out of the section, whose rows
    /// are `list`'s.
    @MainActor
    public func positionsLaidOut<Row>(of list: PaginatedList<Row>) -> Int {
        list.positionsLaidOut(shown: shown, most: most)
    }
}

extension BridgeListedSection {
    /// `BridgePersonSection.positionsLaidOut(of:)` for a section that counts
    /// what the catalogs list too.
    @MainActor
    public func positionsLaidOut<Row>(of list: PaginatedList<Row>) -> Int {
        list.positionsLaidOut(shown: shown, most: most)
    }
}

extension PaginatedList {
    /// How many positions a person's page lays out of a section whose rows are
    /// these: where the delivery of the rows says the section ends, an album,
    /// role or membership section cut at `most`, and `shown` until the rows
    /// arrive. This reads nothing of the list's count, so a count that answers
    /// runs no view that called this.
    @MainActor
    fileprivate func positionsLaidOut(shown: UInt64, most: UInt64) -> Int {
        switch delivered?.sectionEnd {
        case .shown(let rows): return rows
        case .listed(let rows), .listedAlbums(let rows, _),
            .members(let rows, _):
            return min(rows, Int(most))
        // Until the rows arrive. A section's read takes where the section
        // ends from the rows' own variant, and refuses another list's rows.
        case nil: return Int(shown)
        }
    }
}

extension PaginatedList {
    /// The page the Discogs data notice of a membership section opens under
    /// the rows of one of its views: the person's page where `onPersonPage`,
    /// else the whole list. None until the rows arrive, and none for a list of
    /// another section.
    @MainActor
    public func discogsNoticePage(onPersonPage: Bool) -> URL? {
        guard case .members(_, let pages) = delivered?.sectionEnd else {
            return nil
        }
        return onPersonPage ? pages.personPage : pages.seeAll
    }

    /// Where the Discogs data notice under the whole list of an album or role
    /// section with what the catalogs list leads, none until its rows arrive
    /// and where Discogs named no album in it that the library lacks.
    @MainActor
    public var wholeListDiscogsPage: URL? {
        if case .listedAlbums(_, let page) = delivered?.sectionEnd {
            page
        }
        else {
            nil
        }
    }
}
