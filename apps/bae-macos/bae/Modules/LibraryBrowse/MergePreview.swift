import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// What a merge shows before it merges: the two people side by side, each
/// with its picture (an empty one for a person bae has no picture of) and the
/// sections its page has with their counts, a + between them, an arrow, then
/// the one page they become, outlined in the accent, with every section of
/// both under the name the person keeps.
struct MergePreview: View {
    @CountsBody(MergePreview.self)
    private var countsBody

    let preview: BridgeMergePreview
    /// The name the merged page keeps.
    let keptName: String

    var body: some View {
        VStack(alignment: .center, spacing: ThemeSpace.compact) {
            // The two people's cards are as tall as the taller one, with
            // the sign centred between them.
            HStack(alignment: .center, spacing: ThemeSpace.related) {
                card(preview.first.head, sections: preview.first.sections)
                sign("+")
                card(preview.second.head, sections: preview.second.sections)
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
        .frame(maxWidth: .infinity)
        .countsLayout(countsBody)
    }

    private func sign(_ text: String) -> some View {
        Text(verbatim: text)
            .foregroundStyle(Theme.textTertiary)
            .accessibilityHidden(true)
    }

    private func card(
        _ head: BridgePersonHead,
        sections: [BridgeMergeSection]
    ) -> some View {
        card(
            name: head.name,
            picture: head.picture,
            sections: sections,
            wide: false
        )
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
                    Artwork(imageRef: picture, pointSize: 28, cornerRadius: nil)
                        .frame(width: 28, height: 28)
                        .clipShape(Circle())
                }
                else {
                    Circle().fill(Theme.surfaceElevated)
                        .frame(width: 28, height: 28)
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
        .frame(
            maxWidth: .infinity,
            maxHeight: wide ? nil : .infinity,
            alignment: .topLeading
        )
        .background(
            Theme.well,
            in: RoundedRectangle(cornerRadius: ThemeRadius.control)
        )
        .overlay {
            if wide {
                RoundedRectangle(cornerRadius: ThemeRadius.control)
                    .strokeBorder(Theme.accent, lineWidth: 1.5)
            }
        }
        // One person's card reads whole before the next one's.
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder
    private func lines(_ sections: [BridgeMergeSection], wide: Bool)
        -> some View
    {
        let layout =
            wide
            ? AnyLayout(
                HStackLayout(alignment: .top, spacing: ThemeSpace.group)
            )
            : AnyLayout(
                VStackLayout(alignment: .leading, spacing: ThemeSpace.hairline)
            )
        layout {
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
