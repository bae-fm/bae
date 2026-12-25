/// The sites that have a mark of their own, and `website`, the globe, which
/// a site at any other address draws. MusicBrainz draws the globe too: its
/// logo is a music note, and bae draws none. So does each site whose owner's
/// terms do not allow its logo as bae draws marks (apps/BaeKit/SiteMarks.md).
public enum SiteMarkKind: String, CaseIterable, Sendable {
    case bandcamp
    case deezer
    case instagram
    case musiksammler
    case rateyourmusic
    case website

    public init(catalog: BridgeCatalog) {
        switch catalog {
        case .bandcamp: self = .bandcamp
        case .deezer: self = .deezer
        case .musikSammler: self = .musiksammler
        case .rateYourMusic: self = .rateyourmusic
        case .musicBrainz, .discogs, .allMusic, .appleMusic, .genius, .spotify,
            .wikidata:
            self = .website
        }
    }

    public init(site: BridgeLinkSite) {
        switch site {
        case .bandcamp: self = .bandcamp
        case .instagram: self = .instagram
        case .wikipedia, .wikidata, .discogs, .musicBrainz, .allMusic, .youTube,
            .soundCloud, .facebook, .website:
            self = .website
        }
    }
}
