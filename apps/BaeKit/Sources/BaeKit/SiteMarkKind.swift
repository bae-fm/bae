/// The sites that have a mark of their own, and `website`, the globe, which
/// a site at any other address draws. MusicBrainz draws the globe too: its
/// logo is a music note, and bae draws none.
public enum SiteMarkKind: String, CaseIterable, Sendable {
    case wikipedia
    case wikidata
    case discogs
    case allmusic
    case applemusic
    case bandcamp
    case deezer
    case facebook
    case genius
    case instagram
    case musiksammler
    case rateyourmusic
    case soundcloud
    case spotify
    case youtube
    case website

    public init(catalog: BridgeCatalog) {
        switch catalog {
        case .musicBrainz: self = .website
        case .discogs: self = .discogs
        case .allMusic: self = .allmusic
        case .appleMusic: self = .applemusic
        case .bandcamp: self = .bandcamp
        case .deezer: self = .deezer
        case .genius: self = .genius
        case .musikSammler: self = .musiksammler
        case .rateYourMusic: self = .rateyourmusic
        case .spotify: self = .spotify
        case .wikidata: self = .wikidata
        }
    }

    public init(site: BridgeLinkSite) {
        switch site {
        case .wikipedia: self = .wikipedia
        case .wikidata: self = .wikidata
        case .discogs: self = .discogs
        case .musicBrainz: self = .website
        case .allMusic: self = .allmusic
        case .bandcamp: self = .bandcamp
        case .youTube: self = .youtube
        case .instagram: self = .instagram
        case .soundCloud: self = .soundcloud
        case .facebook: self = .facebook
        case .website: self = .website
        }
    }
}
