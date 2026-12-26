import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Credits popover that the menu of a playlist's track opens, over a fake
/// core.
///
/// Spec, §2.4, *A track's credits*.
@MainActor
@Suite("A listed track's Credits", .serialized)
struct TrackCreditsTests {
    private static let harbor = FakePlaylistState.harborLights
    private static let second = FakePlaylistState.secondFloor

    @Test("Credits show their first answer, and a name opens its person")
    func creditsShowTheirFirstAnswerAndANameOpensItsPerson() async throws {
        try await Self.open([Self.piano(Self.harbor, by: "Juno Vale")]) {
            run in
            let row = try run.textFrame(Self.harbor.display.title).center
            var over = try await run.overBudget(.showTrackCredits) {
                try await run.openCredits(at: row)
            }
            try await run.reopenCredits(at: row)
            let name = try await run.layerElement("Juno Vale")
            let words = try run.layerWords(in: name.window)
            for expected in [
                Self.harbor.display.title, "Track 1", "Musicians",
                "Juno Vale", "Piano",
            ] {
                #expect(words.contains(expected), "\(expected): \(words)")
            }
            over += try await run.overBudget(.openFromTrackCredits) {
                try run.press(name)
            }
            #expect(run.popover == nil)
            #expect(
                run.target.uiStore.libraryPages
                    == [.person(Self.personId("Juno Vale"))]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("VoiceOver reads each word of the Credits, in their order")
    func aScreenReaderReadsEachWordOfTheCredits() async throws {
        let answer = BridgeTrackCredits(
            trackId: Self.harbor.trackId,
            title: Self.harbor.display.title,
            positionText: "1",
            sections: [
                .musicians(credits: [
                    Self.credit("Piano", ["Juno Vale", "Tomas Reye"]),
                    Self.credit("Drums", ["Juno Vale"]),
                ])
            ]
        )
        try await Self.open([answer]) { run in
            let row = try run.textFrame(Self.harbor.display.title).center
            try await run.openCredits(at: row)
            try await run.reopenCredits(at: row)
            let words = try run.layerWords(in: try #require(run.popover))
            // What each element reads, in VoiceOver's order, with its role.
            let read =
                try AccessibilityTree.layerNodes(
                    in: try #require(run.popover)
                )
                .compactMap { node in
                    (node.names.first ?? node.valueWords)
                        .map { "\(node.role) \($0)" }
                }
            #expect(
                read == [
                    "AXStaticText \(Self.harbor.display.title)",
                    "AXStaticText Track 1",
                    // The section's name, then its heading.
                    "AXGroup Musicians",
                    "AXStaticText Musicians",
                    // A row of two names reads as one line with its links.
                    "AXStaticText Juno Vale and Tomas Reye",
                    "AXLink Juno Vale",
                    "AXLink Tomas Reye",
                    "AXStaticText Piano",
                    "AXLink Juno Vale",
                    "AXStaticText Drums",
                ]
            )
        }
    }

    @Test("Credits ignore a late answer for the track whose popover closed")
    func creditsIgnoreALateAnswerForAnEarlierTrack() async throws {
        try await Self.open([
            Self.piano(Self.harbor, by: "Juno Vale"),
            Self.piano(Self.second, by: "Tomas Reye"),
        ]) { run in
            let line = run.app.line
            line.hold(read: "TrackCreditsSubscription")
            try await run.openCredits(
                at: try run.textFrame(Self.harbor.display.title).center
            )
            try run.key(.escape)
            try await run.settled("the Credits popover to close") {
                run.popover == nil
            }
            let row = try run.textFrame(Self.second.display.title).center
            try await run.openCredits(at: row)
            line.release(call: "TrackCreditsSubscription")
            try await run.settled()
            try await run.reopenCredits(at: row)
            let words = try run.layerWords(in: try #require(run.popover))
            #expect(words.contains("Tomas Reye"), "\(words)")
            #expect(!words.contains("Juno Vale"), "\(words)")
        }
    }

    @Test("Credits close once their track leaves the library")
    func creditsCloseWhenTheirTrackLeavesTheLibrary() async throws {
        try await Self.open([Self.piano(Self.harbor, by: "Juno Vale")]) {
            run in
            try await run.openCredits(
                at: try run.textFrame(Self.harbor.display.title).center
            )
            let albums = try #require(run.app.handle.albumArea)
            albums.replacePages(of: Self.album.album.id, with: [Self.album])
            try await run.settled("the Credits popover to close") {
                run.popover == nil
            }
        }
    }

    @Test("A failed read of Credits opens its causes from Details")
    func aFailedCreditsReadOpensItsCausesFromDetails() async throws {
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test read failure"
        )
        let line = try #require(DisplayError(failure)).line
        try await Self.open([]) { run in
            let albums = try #require(run.app.handle.albumArea)
            albums.trackCreditsFailure.change { $0 = failure }
            let row = try run.textFrame(Self.harbor.display.title).center
            try await run.openCredits(at: row)
            try await run.reopenCredits(at: row)
            let details = try await run.layerElement("Details")
            let words = try run.layerWords(in: details.window)
            // A centred notice drops the line's closing period.
            #expect(words.contains(String(line.dropLast())), "\(words)")
            let over = try await run.overBudget(.notice(.openDetails)) {
                try run.press(details)
            }
            // The alert is a sheet on the popover.
            let popover = try #require(run.popover)
            let alert = try #require(
                popover.attachedSheet,
                "Details showed no alert"
            )
            let alertWords = try run.alertWords(in: alert)
            #expect(alertWords.contains(line), "\(alertWords)")
            #expect(alertWords.contains("Test read failure"), "\(alertWords)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try await run.closeAlert(saying: line, over: popover)
        }
    }
}

extension TrackCreditsTests {
    /// The album whose tracks have no Credits.
    private static let album = FakeAlbumPage.album(
        number: 40,
        tracks: 3,
        hasCover: false
    )

    /// Opens the page of the playlist Night Drive over a fake core that
    /// answers `credits` for the tracks they name, and runs `body` with the
    /// keys in the window.
    private static func open(
        _ credits: [BridgeTrackCredits],
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        let credited = FakeAlbumPage(
            page: album.page,
            storage: album.storage,
            credits: Dictionary(
                uniqueKeysWithValues: credits.map { ($0.trackId, $0) }
            )
        )
        let person = FakePerson(
            head: BridgePersonHead(
                personId: personId("Juno Vale"),
                name: "Juno Vale",
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            )
        )
        // Enough albums for the grid beside the playlist to fill two rows.
        let others = (1...12)
            .map {
                FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
            }
        try await FakeApp.with(
            albums: others + [credited],
            people: FakePeopleState(persons: [person]),
            playlists: FakePlaylistState.household()
        ) { app in
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.openPlaylistPage("Night Drive")
                try await run.withKeyFocus { try await body(run) }
            }
        }
    }

    private static func personId(_ name: String) -> String {
        "person-" + name.lowercased().replacingOccurrences(of: " ", with: "-")
    }

    private static func credit(_ role: String, _ names: [String])
        -> BridgeDetailsCredit
    {
        BridgeDetailsCredit(
            role: BridgeCreditRole(
                role: .verbatim(text: role),
                qualifiers: []
            ),
            people: names.map {
                BridgeNameLink(
                    name: $0,
                    link: .artist(id: personId($0)),
                    picture: nil
                )
            },
            picture: nil,
            tracks: nil
        )
    }

    /// The Credits of `track` as its piano's, played by `name`.
    private static func piano(_ track: BridgeListedTrack, by name: String)
        -> BridgeTrackCredits
    {
        BridgeTrackCredits(
            trackId: track.trackId,
            title: track.display.title,
            positionText: track == harbor ? "1" : "2",
            sections: [.musicians(credits: [credit("Piano", [name])])]
        )
    }
}
