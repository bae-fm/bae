import Foundation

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
            String(localized: "Website", table: "Person", bundle: .baeKit)
        }
    }
}
