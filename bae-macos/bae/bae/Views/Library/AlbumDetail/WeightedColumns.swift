import SwiftUI

/// Two columns that share the width in proportion to their weights, `spacing`
/// apart, as the board's grid of `1fr 1.4fr` does. Each column takes the
/// height its content needs, and the row is as tall as the taller one.
struct WeightedColumns: Layout {
    let weights: [CGFloat]
    let spacing: CGFloat

    private func widths(for total: CGFloat, count: Int) -> [CGFloat] {
        let room = max(0, total - spacing * CGFloat(count - 1))
        let sum = weights.prefix(count).reduce(0, +)
        return weights.prefix(count).map { room * $0 / sum }
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let total = proposal.width ?? 0
        let widths = widths(for: total, count: subviews.count)
        let height = zip(subviews, widths)
            .map { $0.sizeThatFits(.init(width: $1, height: nil)).height }
            .max()
        return CGSize(width: total, height: height ?? 0)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        var x = bounds.minX
        for (subview, width) in zip(
            subviews,
            widths(for: bounds.width, count: subviews.count)
        ) {
            subview.place(
                at: CGPoint(x: x, y: bounds.minY),
                anchor: .topLeading,
                proposal: .init(width: width, height: bounds.height)
            )
            x += width + spacing
        }
    }
}
