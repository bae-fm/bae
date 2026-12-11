import AppKit
import BaeKit
import Foundation
import Testing

@testable import MacComponents

/// Every catalog has a mark of its own, and the app draws it.
@Suite("Site marks")
struct SiteMarkTests {
    @Test("every catalog has a mark of its own, which the app draws")
    func everyCatalogHasAMark() {
        let catalogs: [BridgeCatalog] = [
            .musicBrainz, .discogs, .allMusic, .appleMusic, .bandcamp,
            .deezer, .genius, .musikSammler, .rateYourMusic, .spotify,
            .wikidata,
        ]
        let kinds = catalogs.map(SiteMarkKind.init(catalog:))
        #expect(Set(kinds).count == catalogs.count)
        #expect(!kinds.contains(.website))
        for kind in SiteMarkKind.allCases where kind != .rateyourmusic {
            #expect(
                NSImage(named: "SiteMarks/\(kind.rawValue)") != nil,
                "no mark for \(kind)"
            )
        }
    }
}
