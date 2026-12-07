import BaeKit
import SwiftUI

/// The heading ("Works", "Releases", "Recordings", "Credits", a person's
/// "Albums" or role) above a group of detail-pane rows. A person's page
/// passes the section's `count`, which shows after the title, and `onSeeAll`
/// when the section lists more than it shows, which puts See all at the
/// heading's end.
struct MacSectionHeader: View {
    let title: String
    var count: UInt64?
    var onSeeAll: (() -> Void)?

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.related) {
            Text(title)
                .themeText(.heading)
                .accessibilityAddTraits(.isHeader)
            if let count {
                Text(count.formatted())
                    .themeText(.heading)
                    .fontWeight(.regular)
                    .foregroundStyle(Theme.textTertiary)
            }
            Spacer(minLength: 0)
            if let onSeeAll {
                Button("See all", action: onSeeAll)
                    .buttonStyle(.accentBorderless)
                    .themeText(.detail)
                    .foregroundStyle(.tint)
                    .accessibilityAddTraits(.isLink)
            }
        }
        .padding(.top, ThemeSpace.inline)
    }
}
