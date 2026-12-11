import BaeKit
import CoreGraphics
import Foundation

/// Where the person is in the import list: the row on top of the table and
/// how far the table is scrolled into it. The list slot holds it, so leaving
/// the import tab and coming back finds the list where it was left.
public struct ImportListPlace: Equatable {
    /// The row on top, as far as the list had loaded it.
    public enum Row: Equatable {
        /// A candidate's row, which core can say where it sits now.
        case candidate(candidateKey: Data)
        /// A group header's row, a broken folder's, or a row whose page the
        /// list had not loaded: core can't say where it sits now, so the
        /// place is its position.
        case atPosition
    }

    public let row: Row
    /// Where the row was when the place was taken.
    public let position: Int
    /// How far into the row the table was scrolled, in points.
    public let offset: CGFloat

    public init(
        row: Row,
        position: Int,
        offset: CGFloat
    ) {
        self.row = row
        self.position = position
        self.offset = offset
    }
}
