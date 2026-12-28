import Foundation

/// What a person's page says above its sections where what the catalogs list
/// for the person is not saved whole, so it doesn't pass for the page of a
/// person whose albums the library holds whole.
public enum PersonListsNotice: Equatable, Sendable {
    /// A catalog has not answered all of a list yet.
    case fetching
    /// bae could not reach a catalog, or has no key to ask it.
    case unreachable
    /// The person links no record of any catalog that lists these.
    case noRecord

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

extension BridgePersonListing {
    /// The notice for the lists' states: a list bae could not read first, as
    /// the lists then may stay short, then one still being read. The person
    /// with no record that lists anything has only the library's page, and a
    /// person with a record for some lists has no notice for the others.
    public var listsNotice: PersonListsNotice? {
        let states = [albums, works, roles]
        if states.contains(.unreachable) { return .unreachable }
        if states.contains(.notAnswered) { return .fetching }
        if states.allSatisfy({ $0 == .noRecord }) { return .noRecord }
        return nil
    }
}
