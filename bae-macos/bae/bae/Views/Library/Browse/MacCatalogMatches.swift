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
                    if let says = match.says.line {
                        Text(verbatim: says)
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

extension BridgeCatalogSays {
    /// What the catalog says of the artist in words, on one line:
    /// MusicBrainz's disambiguation, country and life span; Discogs says
    /// nothing in words.
    var line: String? {
        switch self {
        case .musicBrainz(
            let disambiguation,
            _,
            let country,
            let begin,
            let end
        ):
            let years =
                if let begin, let end {
                    String(localized: "\(begin) to \(end)")
                }
                else {
                    begin ?? end
                }
            return [disambiguation, country, years].compactMap { $0 }
                .commaJoined
        case .discogs:
            return nil
        }
    }
}

extension [String] {
    /// The parts on one line, each after the last with the catalog's comma;
    /// `nil` when there are none.
    var commaJoined: String? {
        guard var line = first else {
            return nil
        }
        for part in dropFirst() {
            line = String(localized: "\(line), \(part)")
        }
        return line
    }
}
