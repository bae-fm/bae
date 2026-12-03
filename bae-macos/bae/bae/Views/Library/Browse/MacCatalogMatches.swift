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
    }

    private func row(_ match: BridgeCatalogArtistMatch) -> some View {
        Button {
            selectedId = match.recordId
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    Text(verbatim: match.name)
                        .themeText(.rowTitle)
                        .foregroundStyle(Theme.textPrimary)
                    if let says = match.says {
                        Text(
                            verbatim: ListFormatter.localizedString(
                                byJoining: says
                            )
                        )
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                    }
                }
                Spacer(minLength: ThemeSpace.related)
                Text(verbatim: match.recordId)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
            }
            .padding(.horizontal, ThemeSpace.related)
            .padding(.vertical, ThemeSpace.related)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                selectedId == match.recordId ? Theme.accentSoft : .clear,
                in: RoundedRectangle(cornerRadius: ThemeRadius.control)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
