import BaeKit
import BaeKitViews
import SwiftUI

/// The widths a credit row sets its name and role in. A track's Credits
/// popover is narrow: its rows have no column for tracks, and the name column
/// is wider.
enum MacCreditColumns {
    static func name(narrow: Bool) -> CGFloat { narrow ? 190 : 160 }
}

/// One row under a hairline: the name, the role beside it, and at the end
/// the tracks the credit covers.
struct MacCreditRow<Name: View, Role: View>: View {
    @CountsBody(MacCreditRow.self)
    private var countsBody

    var narrow = false
    /// How many works the row's work is a part of: a part stands in from the
    /// work it belongs to.
    var depth = 0
    var tracks: String?
    @ViewBuilder
    let name: () -> Name
    @ViewBuilder
    let role: () -> Role

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacHairline()
            HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.group) {
                name()
                    .foregroundStyle(Theme.textPrimary)
                    .padding(.leading, ThemeSpace.edge * CGFloat(depth))
                    .frame(
                        width: MacCreditColumns.name(narrow: narrow),
                        alignment: .leading
                    )
                role()
                    .foregroundStyle(Theme.textSecondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if let tracks {
                    Text(verbatim: tracks)
                        .foregroundStyle(Theme.textTertiary)
                        .lineLimit(1)
                        .fixedSize()
                }
            }
            .themeText(.body)
            .padding(.vertical, ThemeSpace.compact)
        }
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }
}
