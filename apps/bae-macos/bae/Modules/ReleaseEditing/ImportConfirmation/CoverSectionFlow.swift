import SwiftUI

/// Lays out views left to right and wraps to the next row at the width it is
/// given, each view at its own width, as a section's tiles are: a booklet
/// spread is twice as wide as a front cover. The view marked as the section's
/// footer takes a row of its own, `footerSpacing` under the row before it.
struct CoverSectionFlow: Layout {
    var spacing: CGFloat
    var rowSpacing: CGFloat
    var footerSpacing: CGFloat

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let rows = rows(in: proposal.width ?? .infinity, of: subviews)
        let width = rows.map(\.width).max() ?? 0
        let height =
            rows.map(\.height).reduce(0, +)
            + rows.dropFirst().map(\.spacingAbove).reduce(0, +)
        return CGSize(width: width, height: height)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        var y = bounds.minY
        let rows = rows(in: bounds.width, of: subviews)
        for (number, row) in rows.enumerated() {
            if number > 0 { y += row.spacingAbove }
            var x = bounds.minX
            for (index, size) in row.items {
                subviews[index]
                    .place(
                        at: CGPoint(x: x, y: y),
                        anchor: .topLeading,
                        proposal: .unspecified
                    )
                x += size.width + spacing
            }
            y += row.height
        }
    }

    private struct Row {
        /// The space between this row and the one before it.
        var spacingAbove: CGFloat
        var items: [(Int, CGSize)] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    private func rows(in available: CGFloat, of subviews: Subviews) -> [Row] {
        var rows: [Row] = []
        var row = Row(spacingAbove: rowSpacing)
        for index in subviews.indices {
            let size = subviews[index].sizeThatFits(.unspecified)
            if subviews[index][IsCoverSectionFooter.self] {
                if !row.items.isEmpty { rows.append(row) }
                rows.append(
                    Row(
                        spacingAbove: footerSpacing,
                        items: [(index, size)],
                        width: size.width,
                        height: size.height
                    )
                )
                row = Row(spacingAbove: rowSpacing)
                continue
            }
            let needed =
                row.items.isEmpty
                ? size.width : row.width + spacing + size.width
            if !row.items.isEmpty, needed > available {
                rows.append(row)
                row = Row(spacingAbove: rowSpacing)
            }
            row.width =
                row.items.isEmpty
                ? size.width : row.width + spacing + size.width
            row.height = max(row.height, size.height)
            row.items.append((index, size))
        }
        if !row.items.isEmpty { rows.append(row) }
        return rows
    }
}

extension View {
    /// Marks this view as the footer of its `CoverSectionFlow`.
    func coverSectionFooter() -> some View {
        layoutValue(key: IsCoverSectionFooter.self, value: true)
    }
}

private struct IsCoverSectionFooter: LayoutValueKey {
    static let defaultValue = false
}
