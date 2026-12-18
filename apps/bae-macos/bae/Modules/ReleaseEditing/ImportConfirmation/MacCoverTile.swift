import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// What the sheet's tiles and the preview size their pictures by.
enum MacCoverTileLayout {
    /// A tile's picture height; its width follows the picture's shape.
    static let pictureHeight: CGFloat = 112
}

/// One picture in the cover gallery: the picture in its own shape at a fixed
/// height over its name, ringed while the preview shows it. The saved cover's
/// tile has a Cover chip after its name, and an embedded picture's has the
/// number of audio files that hold it under the name. A click shows it in the
/// preview and a double click opens it in the lightbox.
struct MacCoverTile: View {
    @CountsBody(MacCoverTile.self)
    private var countsBody

    let picture: GalleryPicture
    let selected: Bool
    let onFocus: () -> Void
    let onOpenLightbox: () -> Void

    private static let ringWidth: CGFloat = 2
    /// How far outside the picture the ring's outer edge is.
    private static let ringReach = ThemeSpace.line + ringWidth

    var body: some View {
        Button(action: onFocus) {
            PictureWidthColumn(spacing: ThemeSpace.inline) {
                Artwork(
                    content: picture.image,
                    contentMode: .fit,
                    pointSize: 2 * MacCoverTileLayout.pictureHeight,
                    cornerRadius: nil,
                    // The ringed tile's picture is the one the preview
                    // shows large.
                    turn: selected ? .focused : .visible
                )
                .frame(height: MacCoverTileLayout.pictureHeight)
                // The picture's own corners, which Artwork leaves to the
                // view around it when it fits its picture.
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
                // The ring is outside the picture, so it shows on a white
                // scan, and takes none of the layout.
                .overlay {
                    RoundedRectangle(
                        cornerRadius: ThemeRadius.artwork + Self.ringReach
                    )
                    .strokeBorder(
                        selected ? Theme.accent : .clear,
                        lineWidth: Self.ringWidth
                    )
                    .padding(-Self.ringReach)
                }
                HStack(spacing: ThemeSpace.compact) {
                    Text(verbatim: picture.label)
                        .themeText(.rowTitle)
                        .lineLimit(1)
                    if picture.isCover {
                        StatusChip("Cover")
                    }
                }
                if let countLine = picture.countLine {
                    Text(verbatim: countLine)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        .help(picture.label)
        .accessibilityLabel(
            picture.isCover
                ? "\(picture.label), \(String(localized: "Cover"))"
                : picture.label
        )
        .accessibilityAddTraits(selected ? .isSelected : [])
        .simultaneousGesture(
            TapGesture(count: 2)
                .onEnded {
                    onFocus()
                    onOpenLightbox()
                }
        )
        .countsLayout(countsBody)
    }
}

/// A column as wide as its first view, the picture: the lines under it take
/// that width, so a long name truncates and never widens the tile.
private struct PictureWidthColumn: Layout {
    let spacing: CGFloat

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let sizes = sizes(proposal: proposal, subviews: subviews)
        return CGSize(
            width: sizes.first?.width ?? 0,
            height: sizes.map(\.height).reduce(0, +)
                + spacing * CGFloat(max(sizes.count - 1, 0))
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        var y = bounds.minY
        for (subview, size) in zip(
            subviews,
            sizes(proposal: proposal, subviews: subviews)
        ) {
            subview.place(
                at: CGPoint(x: bounds.minX, y: y),
                proposal: ProposedViewSize(size)
            )
            y += size.height + spacing
        }
    }

    private func sizes(proposal: ProposedViewSize, subviews: Subviews)
        -> [CGSize]
    {
        guard let picture = subviews.first else { return [] }
        let first = picture.sizeThatFits(
            ProposedViewSize(width: proposal.width, height: nil)
        )
        let under = ProposedViewSize(width: first.width, height: nil)
        return [first]
            + subviews.dropFirst().map { $0.sizeThatFits(under) }
    }
}
