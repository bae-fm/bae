/// A row's place in a list as a screen drew it: the row, and the list's
/// `topRowMovedBy` then. Core moves the row it follows further down the list,
/// so the place is as far down as the sum grew since.
public struct DrawnListPlace: Equatable, Sendable {
    public let row: Int
    public let movedSince: Int

    public init(row: Int, movedSince: Int) {
        self.row = row
        self.movedSince = movedSince
    }

    /// Where the place is once the list's `topRowMovedBy` is `moved`. Core's
    /// move is of the one row it follows, and the screen may show a row above
    /// that one on top by now, so the move can reach past the list's start,
    /// where no row is.
    public func row(movedBy moved: Int) -> Int {
        max(0, row + moved - movedSince)
    }
}
