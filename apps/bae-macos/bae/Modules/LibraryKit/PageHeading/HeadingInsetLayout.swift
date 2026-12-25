import SwiftUI

/// Places its one child in the library's capped column: as wide as the
/// container, less the inset on each side, which `inset` gives for the
/// container's width.
public struct HeadingInsetLayout: Layout {
    /// The space left of the capped column at a container width.
    let inset: @Sendable (CGFloat) -> CGFloat

    public init(
        inset: @escaping @Sendable (CGFloat) -> CGFloat
    ) {
        self.inset = inset
    }

    public func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        guard let child = subviews.first else { return .zero }
        let width = proposal.width ?? child.sizeThatFits(.unspecified).width
        let side = inset(width)
        let size = child.sizeThatFits(
            ProposedViewSize(
                width: max(0, width - 2 * side),
                height: proposal.height
            )
        )
        return CGSize(width: width, height: size.height)
    }

    public func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        guard let child = subviews.first else { return }
        let side = inset(bounds.width)
        child.place(
            at: CGPoint(x: bounds.minX + side, y: bounds.minY),
            proposal: ProposedViewSize(
                width: max(0, bounds.width - 2 * side),
                height: bounds.height
            )
        )
    }
}
