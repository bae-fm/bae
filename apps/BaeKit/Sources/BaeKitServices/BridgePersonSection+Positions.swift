import BaeKit
import Foundation

extension BridgePersonSection {
    /// How many positions a person's page lays out of the section, whose rows
    /// are `list`'s: where the delivery of the rows says the section ends, an
    /// album, role or membership section cut at `most`, and `shown` until the
    /// rows arrive. This reads nothing of the list's count, so a count that
    /// answers runs no view that called this.
    @MainActor
    public func positionsLaidOut<Row>(of list: PaginatedList<Row>) -> Int {
        guard let delivered = list.delivered else { return Int(shown) }
        switch delivered.sectionEnd {
        case .shown(let rows): return rows
        case .listed(let rows), .members(let rows, _):
            return min(rows, Int(most))
        case nil:
            preconditionFailure(
                "A delivery of a person's section says where the section ends"
            )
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
}
