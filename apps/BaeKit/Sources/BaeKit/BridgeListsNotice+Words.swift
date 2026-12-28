import Foundation

extension BridgeListsNotice {
    /// What a person's page says above its sections where what the catalogs
    /// list for the person is not saved whole, so it doesn't pass for the page
    /// of a person whose albums the library holds whole.
    public var words: String {
        switch self {
        case .fetching:
            String(
                localized:
                    "Fetching more albums and works…",
                table: "Person",
                bundle: .baeKit
            )
        case .unreachable:
            String(
                localized:
                    "bae cannot reach MusicBrainz or Discogs, so these lists may be missing albums and works.",
                table: "Person",
                bundle: .baeKit
            )
        case .noRecord:
            String(
                localized:
                    "bae has no MusicBrainz or Discogs record of this person, so this page lists your library only.",
                table: "Person",
                bundle: .baeKit
            )
        }
    }
}
