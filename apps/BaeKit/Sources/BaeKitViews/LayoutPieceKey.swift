import SwiftUI

/// What part a view plays in the custom layout that places it, which the
/// layout reads from each of its subviews. A view says it with `layoutPiece`,
/// not with `layoutValue` alone, so that it reaches the layout through the
/// work counter's wrappers (`countsLayout`).
public struct LayoutPieceKey: LayoutValueKey {
    public static let defaultValue: (any Sendable)? = nil
}

@available(macOS 15, iOS 18, *)
extension ContainerValues {
    @Entry
    var layoutPiece: (any Sendable)?
}

extension View {
    /// Says the view is `piece` of the layout that places it.
    @available(macOS 15, iOS 18, *)
    public func layoutPiece(_ piece: any Sendable) -> some View {
        containerValue(\.layoutPiece, piece)
            .layoutValue(key: LayoutPieceKey.self, value: piece)
    }
}
