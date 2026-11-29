import BaeKit
import SwiftUI

/// A heading over a run of rows in a plain list, such as Albums on an
/// artist's page. `lead` sets it in to the covers' edge, over rows that lead
/// with a column. `quiet` draws it in secondary text at the footnote's size,
/// for a count over the list.
struct IosListHeading: View {
    private let title: Text
    private let isLead: Bool
    private let isQuiet: Bool

    /// The width of the column that leads a library row, which a `lead`
    /// heading sets its words after.
    private static let leadColumn: CGFloat = 56

    init(_ title: Text, lead: Bool = false, quiet: Bool = false) {
        self.title = title
        self.isLead = lead
        self.isQuiet = quiet
    }

    var body: some View {
        title
            .themeText(isQuiet ? .detail : .heading)
            .foregroundStyle(isQuiet ? Theme.textSecondary : Theme.textPrimary)
            .multilineTextAlignment(.leading)
            .accessibilityAddTraits(.isHeader)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, isQuiet ? ThemeSpace.related : ThemeSpace.section)
            .padding(.bottom, ThemeSpace.compact)
            .padding(.leading, leading)
            .padding(.trailing, ThemeSpace.edge)
    }

    private var leading: CGFloat {
        isLead
            ? ThemeSpace.edge + Self.leadColumn + ThemeSpace.group
            : ThemeSpace.edge
    }
}
