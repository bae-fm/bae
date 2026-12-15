import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What a merge shows before it merges: the two people side by side, each with
/// its picture (an empty one for a person bae has no picture of) and the
/// sections its page has with their counts, a + between them, an arrow, then
/// the one page they become, outlined in the accent, with every section of
/// both under the name the person keeps. It sits in from a sheet's edges.
public struct MergePreview: View {
    @CountsBody(MergePreview.self)
    private var countsBody

    let preview: BridgeMergePreview
    /// The name the merged page keeps.
    let keptName: String

    public init(
        preview: BridgeMergePreview,
        keptName: String
    ) {
        self.preview = preview
        self.keptName = keptName
    }

    private static var pictureSize: CGFloat { 28 }
    private static var outline: CGFloat { 1.5 }

    public var body: some View {
        VStack(alignment: .center, spacing: ThemeSpace.compact) {
            HStack(alignment: .center, spacing: ThemeSpace.related) {
                card(
                    name: preview.first.head.name,
                    picture: preview.first.head.picture,
                    sections: preview.first.sections,
                    wide: false
                )
                sign("+")
                card(
                    name: preview.second.head.name,
                    picture: preview.second.head.picture,
                    sections: preview.second.sections,
                    wide: false
                )
            }
            .fixedSize(horizontal: false, vertical: true)
            sign("↓")
            card(
                name: keptName,
                picture: preview.merged.picture,
                sections: preview.merged.sections,
                wide: true
            )
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, ThemeSpace.related)
        .padding(.bottom, ThemeSpace.group)
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    private func sign(_ text: String) -> some View {
        Text(verbatim: text)
            .themeText(.detail)
            .foregroundStyle(Theme.textTertiary)
            .accessibilityHidden(true)
    }

    private func card(
        name: String,
        picture: BridgeImageRef?,
        sections: [BridgeMergeSection],
        wide: Bool
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            HStack(spacing: ThemeSpace.related) {
                if let picture {
                    Artwork(ImageContent.libraryImage(picture), round: true)
                        .frame(width: Self.pictureSize, height: Self.pictureSize)
                }
                else {
                    Circle()
                        .fill(Theme.surfaceElevated)
                        .frame(width: Self.pictureSize, height: Self.pictureSize)
                }
                Text(verbatim: name)
                    .themeText(.detail)
                    .fontWeight(ThemeText.strong.weight)
                    .lineLimit(1)
            }
            lines(sections, wide: wide)
        }
        .padding(.horizontal, ThemeSpace.inline)
        .padding(.vertical, ThemeSpace.related)
        .frame(maxWidth: .infinity, maxHeight: wide ? nil : .infinity, alignment: .topLeading)
        .background(Theme.well, in: .rect(cornerRadius: ThemeRadius.card))
        .overlay {
            if wide {
                RoundedRectangle(cornerRadius: ThemeRadius.card)
                    .strokeBorder(Theme.accent, lineWidth: Self.outline)
            }
        }
        .accessibilityElement(children: .combine)
    }

    private func lines(_ sections: [BridgeMergeSection], wide: Bool) -> some View {
        let layout =
            wide
            ? AnyLayout(FlowLayout(spacing: ThemeSpace.group, rowSpacing: ThemeSpace.hairline))
            : AnyLayout(VStackLayout(alignment: .leading, spacing: ThemeSpace.hairline))
        return layout {
            ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
                HStack(spacing: ThemeSpace.compact) {
                    Text(verbatim: section.kind.title)
                        .foregroundStyle(Theme.textSecondary)
                    Text(verbatim: section.count.formatted())
                        .foregroundStyle(Theme.textTertiary)
                }
                .themeText(.detail)
            }
        }
    }
}
