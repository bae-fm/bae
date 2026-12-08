import BaeKit
import SwiftUI

/// The artists a catalog's search found, for the person to pick the one to
/// link: each as its name over what the catalog says of it, with the
/// catalog's id at the end.
struct MacCatalogMatches: View {
    let matches: [BridgeCatalogArtistMatch]
    @Binding
    var selectedId: String?

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            ForEach(matches, id: \.recordId) { match in
                row(match)
            }
        }
        // The board's list sits a field inset below the field and an inline
        // gap above the footer.
        .padding(.top, ThemeSpace.fieldInset)
        .padding(.bottom, ThemeSpace.inline)
    }

    private func row(_ match: BridgeCatalogArtistMatch) -> some View {
        // The selected match is the chosen row of a picker, so its text is
        // on-fill on the accent fill, as accent-selection's usage says.
        let selected = selectedId == match.recordId
        return Button {
            selectedId = match.recordId
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    // The board sets the name in the detail type at the
                    // row title's weight.
                    Text(verbatim: match.name)
                        .themeText(.detail)
                        .fontWeight(ThemeText.rowTitle.weight)
                        .foregroundStyle(
                            selected ? Theme.onFill : Theme.textPrimary
                        )
                    if let says = match.says.line {
                        Text(verbatim: says)
                            .themeText(.detail)
                            .foregroundStyle(
                                selected
                                    ? Theme.onFillSecondary
                                    : Theme.textSecondary
                            )
                    }
                }
                Spacer(minLength: ThemeSpace.related)
                Text(verbatim: match.recordId)
                    .themeText(.detail)
                    .foregroundStyle(
                        selected ? Theme.onFillSecondary : Theme.textTertiary
                    )
            }
            .padding(.horizontal, ThemeSpace.fieldInset)
            .padding(.vertical, ThemeSpace.related)
            .frame(maxWidth: .infinity, alignment: .leading)
            // The board fills the selected match with the accent, as a
            // selected row.
            .macSelection(
                selected,
                in: RoundedRectangle(cornerRadius: ThemeRadius.control)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
