import BaeKit
import SwiftUI

/// The bar of a storage usage, split by kind: one segment for each kind in
/// its colour, as wide as its share of the total, at least `thinnest` wide,
/// with `gap` between neighbours. VoiceOver reads it as one image, labelled
/// with each kind and its size.
public struct StorageUsageBar: View {
    @CountsBody(StorageUsageBar.self)
    private var countsBody

    private let usage: StorageUsage

    /// The space between two neighbouring segments.
    private static let gap: CGFloat = 2
    private static let thinnest: CGFloat = 4
    private static let height: CGFloat = 8

    public init(usage: StorageUsage) {
        self.usage = usage
    }

    public var body: some View {
        ShareStack(spacing: Self.gap, thinnest: Self.thinnest) {
            ForEach(usage.segments) { segment in
                RoundedRectangle(cornerRadius: ThemeRadius.bar)
                    .fill(segment.kind.color)
                    .layoutValue(key: ShareKey.self, value: segment.share)
            }
        }
        .frame(height: Self.height)
        .accessibilityElement()
        .accessibilityAddTraits(.isImage)
        .accessibilityLabel(
            Text(
                verbatim: usage.segments
                    .map { "\($0.kind.title) \($0.bytes.fileSizeText)" }
                    .joined(separator: ", ")
            )
        )
        .countsLayout(countsBody)
    }
}

private struct ShareKey: LayoutValueKey {
    static let defaultValue: Double = 0
}

/// A row that gives each child `ShareKey`'s part of the width left after the
/// spacing, at least `thinnest` wide.
private struct ShareStack: Layout {
    let spacing: CGFloat
    let thinnest: CGFloat

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        CGSize(width: proposal.width ?? 0, height: proposal.height ?? 0)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let room = max(
            bounds.width - spacing * CGFloat(max(subviews.count - 1, 0)),
            0
        )
        let sized = widths(
            shares: subviews.map { $0[ShareKey.self] },
            room: room
        )
        var x = bounds.minX
        for (subview, width) in zip(subviews, sized) {
            subview.place(
                at: CGPoint(x: x, y: bounds.minY),
                proposal: ProposedViewSize(width: width, height: bounds.height)
            )
            x += width + spacing
        }
    }

    /// Each share's width in `room`: its share of it, except a segment that
    /// share would leave thinner than `thinnest`, which keeps `thinnest`
    /// and leaves the others the room that is left, so the segments fill
    /// the bar and no more.
    private func widths(shares: [Double], room: CGFloat) -> [CGFloat] {
        var pinned = Set<Int>()
        while true {
            let free = max(room - thinnest * CGFloat(pinned.count), 0)
            let total = shares.indices.filter { !pinned.contains($0) }
                .reduce(0) { $0 + shares[$1] }
            let thin = shares.indices.filter {
                !pinned.contains($0) && total > 0
                    && free * shares[$0] / total < thinnest
            }
            if thin.isEmpty {
                return shares.indices.map {
                    pinned.contains($0)
                        ? thinnest : (total > 0 ? free * shares[$0] / total : 0)
                }
            }
            pinned.formUnion(thin)
        }
    }
}
