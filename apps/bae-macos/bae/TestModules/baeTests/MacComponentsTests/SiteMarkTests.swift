import AppKit
import BaeKit
import Foundation
import Testing

@testable import MacComponents

/// Bandcamp, Deezer, Instagram, Musik-Sammler and Rate Your Music have a mark
/// of their own, and the app draws it. Every other site draws the globe.
@Suite("Site marks")
struct SiteMarkTests {
    @Test("a catalog with a mark has one of its own")
    func eachMarkedCatalogHasItsOwnMark() {
        let catalogs: [BridgeCatalog] = [
            .bandcamp, .deezer, .musikSammler, .rateYourMusic,
        ]
        let kinds = catalogs.map(SiteMarkKind.init(catalog:))
        #expect(Set(kinds).count == catalogs.count)
        #expect(!kinds.contains(.website))
    }

    /// MusicBrainz's logo is a music note, which bae draws nowhere, and the
    /// other owners' terms do not allow their logos as bae draws marks.
    @Test(
        "a catalog without a mark draws the website mark",
        arguments: [
            BridgeCatalog.musicBrainz, .discogs, .allMusic, .appleMusic,
            .genius, .spotify, .wikidata,
        ]
    )
    func aCatalogWithoutAMarkDrawsTheWebsiteMark(catalog: BridgeCatalog) {
        #expect(SiteMarkKind(catalog: catalog) == .website)
    }

    @Test(
        "a site without a mark draws the website mark",
        arguments: [
            BridgeLinkSite.wikipedia, .wikidata, .discogs, .musicBrainz,
            .allMusic, .youTube, .soundCloud, .facebook,
        ]
    )
    func aSiteWithoutAMarkDrawsTheWebsiteMark(site: BridgeLinkSite) {
        #expect(SiteMarkKind(site: site) == .website)
    }

    /// Rate Your Music's mark is drawn in code, and a website's is the
    /// system globe; the asset catalog has every other.
    @Test(
        "the asset catalog has the mark's image",
        arguments: SiteMarkKind.allCases.filter {
            $0 != .rateyourmusic && $0 != .website
        }
    )
    func theCatalogHasTheMark(kind: SiteMarkKind) {
        #expect(NSImage(named: "SiteMarks/\(kind.rawValue)") != nil)
    }
}
