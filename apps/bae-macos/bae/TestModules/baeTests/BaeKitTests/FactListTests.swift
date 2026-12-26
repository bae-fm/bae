import BaeKit
import FakeCore
import Foundation
import Testing

/// A line of facts is joined by the catalog's separator, and a missing fact
/// leaves no empty slot.
@Suite("Fact lists")
struct FactListTests {
    @Test("facts are joined by the separator")
    func joinsFacts() {
        let separator = FactList.separator
        #expect(
            FactList.joined(["Vinyl", "1973"])
                == "Vinyl" + separator + "1973"
        )
    }

    @Test("a missing or empty fact leaves no slot")
    func skipsMissingFacts() {
        let line = FactList.joined([nil, "Vinyl", "", "UK"])
        #expect(line == "Vinyl" + FactList.separator + "UK")
        #expect(FactList.joined([nil, ""]).isEmpty)
    }

    @Test("the glyph is the separator without its spaces")
    func glyphHasNoSpaces() {
        #expect(!FactList.glyph.isEmpty)
        #expect(FactList.separator.contains(FactList.glyph))
        #expect(
            FactList.glyph
                == FactList.glyph.trimmingCharacters(in: .whitespaces)
        )
    }

    @Test("a context before a line reads through the catalog's colon message")
    func contextLine() {
        let error = DisplayError(line: "Disk full")
        #expect(
            error.addingContext("Save failed").line == "Save failed: Disk full"
        )
    }

    @Test("a release named by year and media reads year first")
    func describedName() {
        let name = BridgeReleaseName.described(year: 1997, media: [])
        #expect(
            name.text(reportingTo: BugReports(RecordingBugReporter())) == "1997"
        )
    }

    @Test("a catalog entry with no facts gives no line")
    func catalogSaysOmitsMissingSubtitle() {
        let says = BridgeCatalogSays.musicBrainz(
            disambiguation: nil,
            kind: nil,
            country: nil,
            begin: nil,
            end: nil
        )
        #expect(says.line == nil)
    }

    @Test("a catalog entry's facts are joined with the reader's comma")
    func catalogSaysUsesTheReadersComma() {
        let says = BridgeCatalogSays.musicBrainz(
            disambiguation: "String quartet",
            kind: nil,
            country: "DE",
            begin: "1997",
            end: nil
        )
        #expect(
            says.line(locale: Locale(identifier: "ar"))
                == "String quartet، DE، 1997"
        )
    }

    @Test("a country code with no name is a bug, and reads as a failure")
    func invalidCountryReportsABug() {
        let bugs = RecordingBugReporter()
        let area = BridgeReleaseArea.country(code: "invalid")
        #expect(
            area.text(reportingTo: BugReports(bugs)) == "Something went wrong."
        )
        #expect(bugs.details == ["no name for the country code invalid"])
    }
}
