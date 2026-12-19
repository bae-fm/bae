import Observation
import SwiftUI

/// The height of the shortest row above zero that a list has drawn, which
/// sizes the list's window. A view keeps it in a `@State`: a measure runs a
/// body only where one reads `height`.
@MainActor
@Observable
public final class ShortestRow {
    /// The shortest height measured, nil until a row is measured.
    public private(set) var height: CGFloat?

    public init() {}

    /// Keep `drawn` when it is above zero and below `height`, and say whether
    /// it did.
    @discardableResult
    public func measured(_ drawn: CGFloat) -> Bool {
        guard drawn > 0, drawn < (height ?? .infinity) else { return false }
        height = drawn
        return true
    }
}
