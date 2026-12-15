import BaeKit
import BaeKitViews
import SwiftUI

/// A section's title in the heading type with the section's count after it,
/// in the same size at the body's weight, as the boards head a list's
/// sections. Each board settles the gap between them (`spacing`) and the
/// count's colour (`countTone`).
public struct MacHeadingCount: View {
    @CountsBody(MacHeadingCount.self)
    private var countsBody

    public enum CountTone {
        case secondaryText, tertiaryText
    }

    let title: Text
    let count: Text?
    var spacing: CGFloat = ThemeSpace.compact
    var countTone = CountTone.secondaryText
    /// Whether VoiceOver reads the title as a heading.
    var titleIsHeader = false

    public init(
        title: Text,
        count: Text?,
        spacing: CGFloat = ThemeSpace.compact,
        countTone: CountTone = CountTone.secondaryText,
        titleIsHeader: Bool = false
    ) {
        self.title = title
        self.count = count
        self.spacing = spacing
        self.countTone = countTone
        self.titleIsHeader = titleIsHeader
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: spacing) {
            title
                .themeText(.heading)
                .accessibilityAddTraits(titleIsHeader ? .isHeader : [])
            if let count {
                count
                    .themeText(.heading)
                    .fontWeight(ThemeText.body.weight)
                    .foregroundStyle(
                        countTone == .secondaryText
                            ? Theme.textSecondary : Theme.textTertiary
                    )
            }
        }
        .countsLayout(countsBody)
    }
}
