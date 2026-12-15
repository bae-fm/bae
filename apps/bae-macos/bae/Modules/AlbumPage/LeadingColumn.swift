import BaeKitViews
import SwiftUI

/// Views one under another from the leading edge, each as tall as it is at the
/// column's width. Unlike a `VStack` it asks each view its size once for each
/// width, and no view where its alignment guides are.
struct LeadingColumn: MeasuringLayout {
    let spacing: CGFloat

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) -> CGSize {
        let sizes = sizes(subviews, width: proposal.width, cache: &cache)
        return CGSize(
            width: sizes.map(\.width).max() ?? 0,
            height: sizes.map(\.height).reduce(0, +)
                + spacing * CGFloat(max(0, sizes.count - 1))
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) {
        var y = bounds.minY
        let sizes = sizes(subviews, width: proposal.width, cache: &cache)
        for (view, size) in zip(subviews, sizes) {
            view.place(
                at: CGPoint(x: bounds.minX, y: y),
                proposal: ProposedViewSize(size)
            )
            y += size.height + spacing
        }
    }

    private func sizes(
        _ subviews: Subviews,
        width: CGFloat?,
        cache: inout MeasuredSizes
    ) -> [CGSize] {
        subviews.enumerated()
            .map { index, view in
                cache.size(of: view, at: index, width: width)
            }
    }
}
