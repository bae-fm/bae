import AppKit
import BaeKit
import Foundation
import Testing

@testable import MacComponents

/// Every catalog has a mark of its own, and the app draws it.
@Suite("Site marks")
struct SiteMarkTests {
    @Test("every catalog has a mark of its own")
    func everyCatalogHasItsOwnMark() {
        let catalogs: [BridgeCatalog] = [
            .musicBrainz, .discogs, .allMusic, .appleMusic, .bandcamp,
            .deezer, .genius, .musikSammler, .rateYourMusic, .spotify,
            .wikidata,
        ]
        let kinds = catalogs.map(SiteMarkKind.init(catalog:))
        #expect(Set(kinds).count == catalogs.count)
        #expect(!kinds.contains(.website))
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
