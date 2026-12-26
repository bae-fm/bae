import BaeKit
import BaeKitServices
import CoreGraphics
import Foundation

/// Where the person is in the import list: the row on top of the table and
/// how far the table is scrolled into it. The list slot holds it, so leaving
/// the import tab and coming back finds the list where it was left.
public struct ImportListPlace: Equatable {
    /// The row on top, as far as the list had loaded it.
    public enum Row: Equatable {
        /// A candidate's row, which core follows as rows come or go above it.
        case candidate(candidateKey: Data)
        /// A group header's row, a broken folder's, or a row whose page the
        /// list had not loaded: the list keeps its position.
        case atPosition

        public var candidateKey: Data? {
            guard case .candidate(let candidateKey) = self else { return nil }
            return candidateKey
        }
    }

    public let row: Row
    /// Where the row was when the place was taken.
    public let position: Int
    /// How far into the row the table was scrolled, in points.
    public let offset: CGFloat
    /// The list's `topRowMovedBy` for the rows the table drew when the place was
    /// taken.
    public let moved: Int

    public init(
        row: Row,
        position: Int,
        offset: CGFloat,
        moved: Int
    ) {
        self.row = row
        self.position = position
        self.offset = offset
        self.moved = moved
    }

    /// Where the row is in the rows `list` has now.
    @MainActor
    public func position(
        in list: PaginatedList<BridgeImportListItem>
    ) -> Int {
        list.position(of: position, movedSince: moved)
    }
}
