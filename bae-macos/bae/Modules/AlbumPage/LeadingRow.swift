import BaeKitViews
import SwiftUI

/// Views side by side, each at its own width, but the one at `fill`, which
/// takes the width the others leave. Unlike an `HStack` it asks each view its
/// size once for each width, and no view where its alignment guides are.
struct LeadingRow: MeasuringLayout {
    let spacing: CGFloat
    /// Where each view stands across the row's height.
    var alignment: Across = .center
    /// The view that takes the width the others leave, if one does.
    var fill: Int?

    enum Across {
        case top, center
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) -> CGSize {
        let sizes = sizes(subviews, width: proposal.width, cache: &cache)
        return CGSize(
            width: sizes.map(\.width).reduce(0, +)
                + spacing * CGFloat(max(0, sizes.count - 1)),
            height: sizes.map(\.height).max() ?? 0
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) {
        var x = bounds.minX
        let sizes = sizes(subviews, width: proposal.width, cache: &cache)
        for (view, size) in zip(subviews, sizes) {
            let top =
                switch alignment {
                case .top: bounds.minY
                case .center: bounds.midY - size.height / 2
                }
            view.place(
                at: CGPoint(x: x, y: top),
                proposal: ProposedViewSize(size)
            )
            x += size.width + spacing
        }
    }

    /// Each view's size in a row of `width`.
    private func sizes(
        _ subviews: Subviews,
        width: CGFloat?,
        cache: inout MeasuredSizes
    ) -> [CGSize] {
        var sizes = subviews.enumerated()
            .map { index, view in
                index == fill
                    ? .zero
                    : cache.size(of: view, at: index, width: nil)
            }
        if let fill, subviews.indices.contains(fill) {
            let others =
                sizes.map(\.width).reduce(0, +)
                + spacing * CGFloat(subviews.count - 1)
            sizes[fill] = cache.size(
                of: subviews[fill],
                at: fill,
                width: width.map { max(0, $0 - others) }
            )
        }
        return sizes
    }
}
