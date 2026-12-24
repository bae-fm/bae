import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// An edit of a track or of the album's artists that the person makes while
/// core has yet to store the one before it. Spec §3.6.
extension ImportPaneLookupTests {
    private nonisolated static let artists = [
        "Guest One", "Guest Two", "Guest Three",
    ]
    private nonisolated static let typedArtist = "Guest Four"
    private nonisolated static let typedTitle = "Edited Track Title"
    private nonisolated static let track = MappingFixtures.trackEdit(
        0,
        title: "Track 1",
        file: .standalone(fileId: "1.flac")
    )

    @Test("A second credit removal keeps the first one")
    func aSecondRemovalKeepsTheFirst() async throws {
        try await Self.withDraft { run in
            let call = "import.setCandidateAlbumPeople"
            try await run.withKeyFocus {
                let field = try #require(
                    try run.element(
                        startingWith: Self.artists[0],
                        as: .button
                    )
                )
                try HostedInput.click(field, in: run.window)
                let first = try await run.layerControl(
                    named: "Remove \(Self.artists[0])",
                    "the first credit's Remove button"
                )
                let second = try await run.layerControl(
                    named: "Remove \(Self.artists[1])",
                    "the second credit's Remove button"
                )
                run.app.line.hold(call: call)
                try run.press(first)
                try await run.settled("the first removal to be sent") {
                    run.calls(call).count == 1
                }
                try run.press(second)
                try await run.settled()
                try await Self.handOnBoth(call, in: run)
            }
            let kept = Self.credits([Self.artists[2]]).map(\.credited)
            #expect(
                run.calls(call).last?.hasSuffix(", \(kept)") == true,
                "\(run.calls(call))"
            )
            #expect(
                try run.element(named: Self.artists[2], as: .button) != nil,
                "the field names the artist left: \(run.shownWords())"
            )
        }
    }

    @Test("An artist picked for a track keeps the title typed before it")
    func anArtistPickKeepsTheTypedTitle() async throws {
        try await Self.withDraft { run in
            let call = "import.setCandidateTrackEdit"
            try await run.withKeyFocus {
                try await ImportPaneFixture.type(
                    Self.typedTitle,
                    into: try run.control("Title", as: .textField),
                    named: "Title",
                    in: run
                )
                run.app.line.hold(call: call)
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls(call).count == 1
                }
                // The track takes the album's artists, so its field says so.
                try HostedInput.click(
                    try run.control("Album artist"),
                    in: run.window
                )
                let dropdown = try await run.layerElement("Person").window
                let search = try #require(
                    dropdown.firstResponder as? NSTextView
                )
                search.insertText(
                    Self.typedArtist,
                    replacementRange: search.selectedRange()
                )
                let add = try await run.layerControl(
                    containing: "as a new person",
                    "the dropdown's Add row"
                )
                try run.press(add)
                try await run.settled()
                try await Self.handOnBoth(call, in: run)
            }
            var expected = Self.track
            expected.title = Self.typedTitle
            expected.personAssignments = .explicit(assignments: [
                PreviewData.artistCredit(Self.typedArtist)
            ])
            #expect(
                run.calls(call).last?.hasSuffix(", \(expected)") == true,
                "\(run.calls(call))"
            )
            #expect(
                try Self.field("Title", shows: Self.typedTitle, in: run),
                "the row keeps the title: \(run.shownWords())"
            )
            #expect(
                try run.element(named: Self.typedArtist, as: .button) != nil,
                "the row names the picked artist: \(run.shownWords())"
            )
        }
    }

    /// Hands on core's answers to the two writes asked for while `call` is
    /// held, each with its new rows before it, in the order they arrive.
    private static func handOnBoth(
        _ call: String,
        in run: HarnessWindow
    ) async throws {
        #expect(run.app.line.handOnHeld(call: call))
        try await run.settled("the second write to be sent") {
            run.calls(call).count == 2
        }
        #expect(run.app.line.handOnHeld(call: call))
        try await run.settled()
    }

    /// Opens the pane on a draft with three album artists and one track, which
    /// takes them, and runs `body`. Core stores the album's artists and the
    /// track.
    private static func withDraft(
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        var candidate = FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: PreviewMappingTable(
                    images: [],
                    trackSides: [
                        MappingFixtures.flatSide([
                            MappingFixtures.audioRow(
                                1,
                                track: track,
                                lengthMs: 200_000
                            )
                        ])
                    ],
                    files: [],
                    untitledTrackCount: 0
                ),
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
        candidate.albumArtists = field(credits(artists))
        var people = FakePeopleState()
        people.artistMatches = ["": [], typedArtist: []]
        try await ImportPaneFixture.open(
            candidate: candidate,
            people: people,
            debounceClock: ManualClock()
        ) { fake in
            fake.candidates.write.change { $0 = store }
        } _: { run in
            try await body(run)
        }
    }

    private nonisolated static func store(
        _ command: FakeImportCandidates.Command,
        in candidate: FakeImportCandidates.Candidate
    ) throws -> FakeImportCandidates.Candidate {
        var after = candidate
        switch command {
        case .setAlbumPeople(let assignments):
            after.albumArtists = field(credits(of: assignments))
        case .setTrack(let track):
            guard
                case .track(var row) = candidate.tracks?.sides.first?.runs.first
            else { throw ImportPaneFixture.unexpected(command) }
            row.track = track
            if case .explicit(let assignments) = track.personAssignments {
                row.artist = .own(field: field(credits(of: assignments)))
            }
            after.tracks = BridgeCandidateTracks(sides: [
                MappingFixtures.flatSide([.track(row: row)])
            ])
        default:
            throw ImportPaneFixture.unexpected(command)
        }
        return after
    }

    private nonisolated static func credits(
        _ names: [String]
    ) -> [BridgeStandingCredit] {
        names.map { name in
            BridgeStandingCredit(
                credited: PreviewData.pickedArtist(
                    name,
                    personId: "credit-\(name)"
                ),
                standing: .library(image: nil)
            )
        }
    }

    private nonisolated static func credits(
        of assignments: [BridgeCredited]
    ) -> [BridgeStandingCredit] {
        assignments.map {
            BridgeStandingCredit(
                credited: $0,
                standing: .library(image: nil)
            )
        }
    }

    private nonisolated static func field(
        _ credits: [BridgeStandingCredit]
    ) -> BridgeArtistField {
        BridgeArtistField(standing: .library, credits: credits)
    }
}
