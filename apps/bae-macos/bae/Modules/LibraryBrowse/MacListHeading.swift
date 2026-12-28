import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The heading ("Works", "Releases", "Recordings", "Credits", a person's
/// "Albums" or role) above a group of detail-pane rows. A person's page
/// passes the section's `count`, which shows after the title, how many of
/// them the library holds (`held`), which shows beside it when the section
/// lists some the library lacks, and `onSeeAll` when the section lists more
/// than it shows, which puts See all at the heading's end.
struct MacListHeading: View {
    @CountsBody(MacListHeading.self)
    private var countsBody

    let title: String
    var count: UInt64?
    var held: UInt64?
    var onSeeAll: (() -> Void)?

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.related) {
            MacHeadingCount(
                title: Text(title),
                count: countText,
                spacing: ThemeSpace.related,
                countTone: .tertiaryText,
                titleIsHeader: true
            )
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
        .countsLayout(countsBody)
    }

    private var countText: Text? {
        guard let count else { return nil }
        guard let held, held < count else { return Text(count.formatted()) }
        return Text(
            "\(Int(count)), \(Int(held)) in your library",
            tableName: "Person",
            bundle: .baeKit
        )
    }
}
