import SwiftUI

/// The sizes a layout's views answered in this layout, by the width proposed
/// to them, so that each view is asked once for each width.
private struct MeasuredSizes {
    private var sizes: [[(width: CGFloat?, size: CGSize)]]

    init(views: Int) {
        sizes = Array(repeating: [], count: views)
    }

    mutating func size(
        of view: LayoutSubview,
        at index: Int,
        width: CGFloat?
    ) -> CGSize {
        if let known = sizes[index].first(where: { $0.width == width }) {
            return known.size
        }
        let size = view.sizeThatFits(
            ProposedViewSize(width: width, height: nil)
        )
        sizes[index].append((width, size))
        return size
    }
}

/// Views one under another from the leading edge, each as tall as it is at the
/// column's width. Unlike a `VStack` it asks each view its size once for each
/// width, and no view where its alignment guides are.
struct LeadingColumn: Layout {
    let spacing: CGFloat

    struct Cache {
        fileprivate var measured: MeasuredSizes
    }

    func makeCache(subviews: Subviews) -> Cache {
        Cache(measured: MeasuredSizes(views: subviews.count))
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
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
        cache: inout Cache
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
        cache: inout Cache
    ) -> [CGSize] {
        subviews.enumerated()
            .map { index, view in
                cache.measured.size(of: view, at: index, width: width)
            }
    }

    func explicitAlignment(
        of guide: HorizontalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }

    func explicitAlignment(
        of guide: VerticalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }
}

/// Views side by side, each at its own width, but the one at `fill`, which
/// takes the width the others leave. Unlike an `HStack` it asks each view its
/// size once for each width, and no view where its alignment guides are.
struct LeadingRow: Layout {
    let spacing: CGFloat
    /// Where each view stands across the row's height.
    var alignment: Across = .center
    /// The view that takes the width the others leave, if one does.
    var fill: Int?

    enum Across {
        case top, center
    }

    struct Cache {
        fileprivate var measured: MeasuredSizes
    }

    func makeCache(subviews: Subviews) -> Cache {
        Cache(measured: MeasuredSizes(views: subviews.count))
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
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
        cache: inout Cache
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
        cache: inout Cache
    ) -> [CGSize] {
        var sizes = subviews.enumerated()
            .map { index, view in
                index == fill
                    ? .zero
                    : cache.measured.size(of: view, at: index, width: nil)
            }
        if let fill, subviews.indices.contains(fill) {
            let others =
                sizes.map(\.width).reduce(0, +)
                + spacing * CGFloat(subviews.count - 1)
            sizes[fill] = cache.measured.size(
                of: subviews[fill],
                at: fill,
                width: width.map { max(0, $0 - others) }
            )
        }
        return sizes
    }

    func explicitAlignment(
        of guide: HorizontalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }

    func explicitAlignment(
        of guide: VerticalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }
}
