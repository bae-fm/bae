import BaeKit
import BaeKitViews
import SwiftUI

/// The artists a catalog's search found, for the person to pick the one to
/// link: each as its name over what the catalog says of it, with the
/// catalog's id at the end.
struct MacCatalogMatches: View {
    @CountsBody(MacCatalogMatches.self)
    private var countsBody

    let matches: [BridgeCatalogArtistMatch]
    /// The match selected before the person picks one.
    let preselectedId: String?
    /// The match the person clicked. The list reads it itself, so a pick runs
    /// no view of the sheet around it.
    @Binding
    var pickedId: String?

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
        .countsLayout(countsBody)
    }

    private func row(_ match: BridgeCatalogArtistMatch) -> some View {
        // The selected match is the chosen row of a picker, so its text is
        // on-fill on the accent fill, as accent-selection's usage says: the
        // name takes the selection's own colour.
        let selected = (pickedId ?? preselectedId) == match.recordId
        return Button {
            pickedId = match.recordId
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    // The board sets the name in the detail type at the
                    // row title's weight.
                    Text(verbatim: match.name)
                        .themeText(.detail)
                        .fontWeight(ThemeText.rowTitle.weight)
                    if let says = match.says.line {
                        Text(verbatim: says)
                            .themeText(.detail)
                            .foregroundStyle(
                                MacSelectionText.secondary(selected)
                            )
                    }
                }
                Spacer(minLength: ThemeSpace.related)
                Text(verbatim: match.recordId)
                    .themeText(.detail)
                    .foregroundStyle(MacSelectionText.tertiary(selected))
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
