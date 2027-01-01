import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The identifier band's presses, fields and answers, and what a screen reader
/// reads of it. Spec §3.5.
@MainActor
@Suite("Identifier band")
struct IdentifierBandTests {
    @Test
    func aPressOnAChipSendsOneEditWithThatIdentifier() async throws {
        let pane = BandPane(run: Self.statedRun)
        try await Self.hosting(pane) { band in
            try await band.interact(.identifierBand(.leaveOutBarcode)) {
                try band.click("Barcode, 0412345678902")
            }
            #expect(
                pane.take() == [
                    .setBarcodeExcluded(code: "0412345678902", excluded: true)
                ]
            )

            try await band.interact(.identifierBand(.listCatalogNumbers)) {
                try band.click("+2 more")
            }
            #expect(pane.take() == [])
            try await band.interact(.identifierBand(.chooseCatalogNumber)) {
                try band.click("Catalog #, HR-1042")
            }
            #expect(pane.take() == [.chooseCatalog(number: "HR-1042")])
        }
    }

    @Test(AppHost.foreground)
    func aPressOnTheIsrcCountListsTheCodes() async throws {
        let pane = BandPane(run: Self.statedRun)
        try await Self.hosting(pane) { band in
            try await band.interact(.identifierBand(.listIsrcs)) {
                try band.click("+10")
            }
            #expect(try await Self.listed(band).contains("XX0000000011"))
            #expect(pane.take() == [])
        }
    }

    @Test
    func aPressOnRetryAsksTheFailedLookupsAgain() async throws {
        var run = Self.bareRun
        run.isrc = Self.isrcs(
            chip: .init(look: .on, trailing: .failed(failure: .network))
        )
        let pane = BandPane(run: run)
        try await Self.hosting(pane) { band in
            // The warning beside Retry says why the lookup failed.
            let help = try AccessibilityTree.helpTag(
                of: band.window,
                role: kAXImageRole,
                saying: "Failed",
                subject: "the identifier band"
            )
            #expect(help == "Could not reach the metadata provider")

            try await band.interact(.identifierBand(.retryLookups)) {
                try band.click("Retry")
            }

            #expect(pane.retries == 1)
            #expect(pane.take() == [])
        }
    }

    @Test
    func leavingAChangedTitleFieldSearchesByTheNewWords() async throws {
        let pane = BandPane(run: Self.searchedRun)
        try await Self.hosting(pane) { band in
            try await Self.focus("Artist", in: band)
            try await band.interact(.identifierBand(.leaveUnchangedTitle)) {
                try await Self.focus("Title", in: band)
            }
            #expect(pane.searches == [])

            try await Self.focus("Artist", in: band)
            try HostedInput.type("J", in: band.window)
            try await band.interact(.identifierBand(.leaveChangedTitle)) {
                try await Self.focus("Title", in: band)
            }

            #expect(pane.searches == [["Low Tide Hours", "J"]])
            // The run's words still hold the old artist, so the field keeps
            // the typed one.
            #expect(try band.textField("Artist").valueWords == "J")
        }
    }

    @Test
    func leavingAClearedTitleFieldKeepsItCleared() async throws {
        let pane = BandPane(run: Self.searchedRun)
        try await Self.hosting(pane) { band in
            try await Self.focus("Title", in: band)
            try HostedInput.keyDown(.delete, in: band.window)
            try await band.interact(.identifierBand(.leaveClearedTitle)) {
                try await Self.focus("Artist", in: band)
            }
            #expect(pane.searches == [["", "Mara Quill"]])

            // The run's words still hold the old title, and the next search
            // keeps the title cleared.
            try HostedInput.type("J", in: band.window)
            try await Self.focus("Title", in: band)
            #expect(pane.searches == [["", "Mara Quill"], ["", "J"]])

            // A run's new words replace what the fields hold.
            var run = Self.searchedRun
            run.search = .searched(
                album: "Harbour Notes",
                artist: "J",
                chip: .init(look: .found, trailing: .nothing)
            )
            pane.run = run
            try await band.settle()
            #expect(try band.textField("Title").valueWords == "Harbour Notes")
        }
    }

    @Test(AppHost.foreground)
    func aScreenReaderReadsEachChipAndEachCode() async throws {
        let pane = BandPane(run: Self.statedRun)
        try await Self.hosting(pane) { band in
            let expected = [
                "Disc ID, v8n2Kq1Z",
                "Barcode, 0412345678901",
                "Barcode, 0412345678902",
                "ISRC", "XX0000000001", "+10", "Searching…",
                "+2 more",
            ]
            #expect(try Self.read(band.elements()) == expected)

            try band.click("+10")
            try await band.settle("the codes to be listed") {
                band.window.childWindows?.isEmpty == false
            }

            #expect(try await Self.listed(band) == Self.codes)
        }
    }

    @Test
    func anAnswerForOneChipRendersThatChipAndNoOther() async throws {
        // The ISRC chip ends the band, so no chip moves as its width changes.
        var run = Self.statedRun
        run.catalog = .noneFound
        let pane = BandPane(run: run)
        try await Self.hosting(pane) { band in
            let before = try Self.read(band.elements())
            run.isrc = Self.isrcs(
                chip: .init(look: .found, trailing: .nothing)
            )

            try await band.interact(.identifierBand(.takeIsrcAnswer)) {
                pane.run = run
            }

            // The chips' boxes are what the chips draw.
            #expect(band.bodiesRun(of: "MacIdentifierChipFrame") == 1)
            #expect(
                try Self.read(band.elements())
                    == before.filter { $0 != "Searching…" }
            )
        }
    }

    @Test
    func aChipsValueEndsByTheChipsRightEdgeInEnglish() async throws {
        // The ISRC chip of one code that found releases ends with its value.
        var run = Self.bareRun
        run.isrc = .read(
            isrcs: [Self.codes[0]],
            lookup: .found(count: 1),
            chip: .init(look: .found, trailing: .nothing)
        )
        try await Self.hosting(BandPane(run: run)) { band in
            let nodes = try band.elements()
            let value = try #require(
                nodes.first { $0.textWords == Self.codes[0] }
            )
            let words = try #require(value.wordsBox)
            let chip = nodes[try #require(value.parent)]
            // The words' box ends a fraction of a point inside the text's
            // frame, which layout rounds to a pixel.
            let gap = chip.frame.maxX - words.maxX
            #expect(abs(gap - (ThemeSpace.line + ThemeSpace.compact)) < 0.5)
        }
    }

    // MARK: - The runs

    private static let codes = (1...11)
        .map { String(format: "XX00000000%02d", $0) }

    private static var bareRun: BridgeIdentifyRun {
        BridgeIdentifyRun(
            providers: [.musicBrainz, .discogs],
            discId: .read(discs: []),
            barcode: .rows(rows: []),
            catalog: .numbers(rows: [], candidates: []),
            isrc: .read(
                isrcs: [codes[0]],
                lookup: .noMatch,
                chip: .init(look: .on, trailing: .nothing)
            ),
            search: .notNeeded,
            foundKinds: [],
            readingArtwork: false,
            artworkImage: nil
        )
    }

    private static func isrcs(chip: BridgeChipState) -> BridgeIsrcStep {
        .read(isrcs: codes, lookup: .lookingUp, chip: chip)
    }

    /// A Disc ID, two barcodes, the ISRCs still asked about, and two catalog
    /// numbers that no release confirms.
    private static var statedRun: BridgeIdentifyRun {
        func barcode(_ value: String) -> BridgeSignalValueRow {
            BridgeSignalValueRow(
                value: value,
                excluded: false,
                chip: .init(look: .on, trailing: .nothing)
            )
        }
        var run = bareRun
        run.discId = .read(discs: [
            BridgeDiscIdRow(
                discId: "v8n2Kq1Z",
                lookup: .noMatch,
                chip: .init(look: .on, trailing: .nothing)
            )
        ])
        run.barcode = .rows(rows: [
            barcode("0412345678901"), barcode("0412345678902"),
        ])
        run.catalog = .numbers(
            rows: [],
            candidates: ["HR-1042", "HR-1042-2"]
                .map { BridgeCatalogCandidate(value: $0) }
        )
        run.isrc = isrcs(chip: .init(look: .on, trailing: .searching))
        return run
    }

    /// A run that searched by its title and found releases.
    private static var searchedRun: BridgeIdentifyRun {
        var run = bareRun
        run.search = .searched(
            album: "Low Tide Hours",
            artist: "Mara Quill",
            chip: .init(look: .found, trailing: .nothing)
        )
        return run
    }

    // MARK: - The hosted band

    private static func hosting(
        _ pane: BandPane,
        _ body: (HostedComponent) async throws -> Void
    ) async throws {
        try await HostedComponent.hosting(
            Band(pane: pane),
            size: NSSize(width: 600, height: 240),
            body
        )
    }

    /// The words a screen reader reads, in order.
    private static func read(_ nodes: [AccessibilityTree.Node]) -> [String] {
        nodes.flatMap(\.namesAndValueWords)
    }

    /// The words a screen reader reads in the popover over the band, once the
    /// accessibility API lists the popover.
    private static func listed(_ band: HostedComponent) async throws
        -> [String]
    {
        let popover = try #require(band.window.childWindows?.first)
        try await Wait.untilListed(popover)
        return try read(
            AccessibilityTree.read(of: popover, subject: "the popover").nodes
        )
    }

    /// Clicks the field named `name`, which takes the keys, and selects its
    /// words.
    private static func focus(
        _ name: String,
        in band: HostedComponent
    ) async throws {
        try await band.focusTextField(name)
        let editor = try #require(band.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
    }
}

/// What the band is given and what it sends.
@MainActor
@Observable
private final class BandPane {
    var run: BridgeIdentifyRun
    var listsCatalogCandidates = false
    private(set) var edits: [BridgeLookupChoiceEdit] = []
    private(set) var retries = 0
    private(set) var searches: [[String]] = []

    init(run: BridgeIdentifyRun) {
        self.run = run
    }

    func send(_ edit: BridgeLookupChoiceEdit) {
        edits.append(edit)
    }

    func retry() {
        retries += 1
    }

    func search(album: String, artist: String) {
        searches.append([album, artist])
    }

    /// The edits sent since the last take.
    func take() -> [BridgeLookupChoiceEdit] {
        defer { edits = [] }
        return edits
    }
}

private struct Band: View {
    @Bindable
    var pane: BandPane

    var body: some View {
        MacIdentifierBand(
            run: pane.run,
            onToggleLookup: pane.send,
            onRetryFailed: pane.retry,
            onEditTitleSearch: pane.search,
            listsCatalogCandidates: $pane.listsCatalogCandidates
        )
        .frame(maxHeight: .infinity, alignment: .top)
    }
}
