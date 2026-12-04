import Foundation

// The words a person page names its sources, links and sections with, for
// every app: the names of sites and catalogs are not translated, and the
// rest come from the `Person` table.

extension BridgeLinkSite {
    /// The site's name on a link, never its web address.
    public var name: String {
        switch self {
        case .wikipedia: "Wikipedia"
        case .wikidata: "Wikidata"
        case .discogs: "Discogs"
        case .musicBrainz: "MusicBrainz"
        case .allMusic: "AllMusic"
        case .bandcamp: "Bandcamp"
        case .youTube: "YouTube"
        case .instagram: "Instagram"
        case .soundCloud: "SoundCloud"
        case .facebook: "Facebook"
        case .website:
            String(localized: "Website", table: "Person", bundle: .module)
        }
    }
}

extension BridgePersonSectionKind {
    /// The words a person page's section heading and its Back button use.
    public var title: String {
        switch self {
        case .albums:
            String(localized: "Albums", table: "Person", bundle: .module)
        case .works:
            String(localized: "Works", table: "Person", bundle: .module)
        case .members:
            String(localized: "Members", table: "Person", bundle: .module)
        case .memberOf:
            String(localized: "Member of", table: "Person", bundle: .module)
        case .role(let heading, _): heading.text
        }
    }
}

extension BridgePersonSource {
    /// The source's name on a menu line or a From line.
    public var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        }
    }
}

extension BridgeFetchedSource {
    /// The source's name on a pictures section's heading.
    public var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        case .commons:
            String(
                localized: "Wikimedia Commons",
                table: "Person",
                bundle: .module
            )
        }
    }
}
