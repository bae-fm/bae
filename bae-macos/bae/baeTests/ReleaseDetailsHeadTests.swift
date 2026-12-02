import AppKit
import BaeKit
import Foundation
import Testing

@testable import bae

/// The Details sheet's head says what the release states, in the lines the
/// board draws, and its catalogs list each with a mark of its own.
@Suite("Release details head")
struct ReleaseDetailsHeadTests {
    private func names(_ names: String...) -> BridgeFactLine {
        BridgeFactLine(
            separator: .localized(key: "core.label.list_separator"),
            terms: names.map { .worded(label: .verbatim(text: $0)) }
        )
    }

    private func details(
        facts: [BridgeReleaseFact],
        records: [BridgeReleaseRecord] = []
    ) -> BridgeReleaseDetails {
        BridgeReleaseDetails(
            releaseId: "release",
            albumId: "album",
            title: "Title",
            artistLine: .named("Artist"),
            cover: nil,
            releaseSections: [
                .release(facts: facts), .catalogs(records: records),
            ],
            creditSections: []
        )
    }

    @Test("the edition line joins the label and number, then the country")
    func editionLine() {
        let head = details(facts: [
            .label(line: names("Harbor Records")),
            .catalogNumber(line: names("HR-1042")),
            .released(year: 1992),
            .length(duration: .minutesOnly(minutes: 52)),
        ])
        #expect(head.headLines.first == "Harbor Records HR-1042")
        #expect(head.headLines.count == 2)
        #expect(head.releasedYear == 1992)
    }

    @Test("a release that states nothing has no lines and no year")
    func statesNothing() {
        let head = details(facts: [])
        #expect(head.headLines.isEmpty)
        #expect(head.releasedYear == nil)
    }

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
