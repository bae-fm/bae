import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import ReleaseEditing
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The pane's track rows: a title being typed while another write changes
/// the table. Spec §3.6.
extension ImportPaneLookupTests {
    @Test("The title of a track removed while it is typed is refused")
    func theTitleBeingTypedInARemovedTrackIsRefused() async throws {
        try await Self.refusesTheTitleTypedInARowThatGoes(
            [MappingFixtures.pairedRow(1)],
            budget: .removeTheTypedTrack
        )
    }

    @Test("A title typed in a row that takes other audio is refused")
    func theTitleBeingTypedInARowThatTakesOtherAudioIsRefused() async throws {
        let playingOtherAudio = MappingFixtures.audioRow(
            3,
            track: MappingFixtures.trackEdit(
                1,
                title: "Track 2",
                file: .standalone(fileId: "3.flac")
            ),
            lengthMs: 203_000
        )
        try await Self.refusesTheTitleTypedInARowThatGoes(
            [MappingFixtures.pairedRow(1), playingOtherAudio],
            budget: .changeTheAudioUnderATypedTitle
        )
    }

    /// Types over the second track's title, delivers `after`, a table of
    /// another write that lacks that row, and checks that core gets the title
    /// for the row and that the pane says why core refused it.
    private static func refusesTheTitleTypedInARowThatGoes(
        _ after: [BridgeTrackTableRun],
        budget: ImportPaneInteraction
    ) async throws {
        let rows = [
            MappingFixtures.pairedRow(1), MappingFixtures.pairedRow(2),
        ]
        let clock = ManualClock()
        try await ImportPaneFixture.openInMainWindow(
            candidate: candidate(rows),
            debounceClock: clock
        ) { fake in
            refuseTrackChanges(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await type(
                    "Title New",
                    over: "Track 2",
                    of: "Title",
                    in: run
                )
                let over = try await run.overBudget(
                    .importPane(budget),
                    settling: "the reason to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try deliverTracks(after, in: run)
                    try await run.settled("the typed-in row to leave") {
                        try !field("Title", shows: "Title New", in: run)
                    }
                    // The pause that ends the typing sends the text.
                    clock.advance(by: CommittedTextField.commitDelay)
                }
                let alert = try #require(run.window.attachedSheet)
                #expect(try run.alertWords(in: alert).contains(trackRowGone))
                try await dismissAlert(in: run)
                let sent = titleSent("Title New", to: rows[1])
                #expect(
                    run.calls("import.changeCandidateTrack")
                        .map { $0.hasSuffix(sent) } == [true]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A title being typed keeps its field when a run above it goes")
    func aTitleBeingTypedKeepsItsFieldWhenARunAboveGoes() async throws {
        let sheet = BridgeTrackTableRun.sheet(
            sheet: MappingFixtures.sheetGroup(
                container: MappingFixtures.container,
                assigned: nil
            ),
            rows: MappingFixtures.pairedRow(1).rows
        )
        let below = MappingFixtures.pairedRow(2)
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidate([sheet, below])
        ) { fake in
            Self.takeTrackChanges(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.type(
                    "Title New",
                    over: "Track 2",
                    of: "Title",
                    in: run
                )
                let over = try await run.overBudget(
                    .importPane(.removeRunAboveATypedTitle),
                    settling: "the sheet's track to leave",
                    until: {
                        (try? Self.field("Title", shows: "Track 1", in: run))
                            == false
                    }
                ) {
                    try Self.deliverTracks([below], in: run)
                }
                let editor = try #require(
                    run.window.firstResponder as? NSTextView
                )
                #expect(editor.string == "Title New")
                #expect(run.calls("import.changeCandidateTrack").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                // The field with the keys is still the second track's.
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls("import.changeCandidateTrack").count == 1
                }
                #expect(
                    run.calls("import.changeCandidateTrack").first?
                        .hasSuffix(Self.titleSent("Title New", to: below))
                        == true
                )
            }
        }
    }

    /// What the alert says when core refuses a title typed in a track row
    /// that is gone.
    private static let trackRowGone =
        "Could not change that track: That row no longer exists, so bae did not save your text."

    /// The fixture's folder, whose flat table is `runs`.
    private static func candidate(
        _ runs: [BridgeTrackTableRun]
    ) -> FakeImportCandidates.Candidate {
        FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: PreviewMappingTable(
                    images: [],
                    trackSides: [MappingFixtures.flatSide(runs)],
                    files: [],
                    untitledTrackCount: 0
                ),
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
    }

    /// Hands the pane a table of `runs`, as a write the pane did not make
    /// would.
    private static func deliverTracks(
        _ runs: [BridgeTrackTableRun],
        in run: HarnessWindow
    ) throws {
        let fake = run.app.handle.fakeImport
        var candidate = try #require(
            fake.candidates.candidates.value[ImportPaneFixture.key]
        )
        candidate.tracks = BridgeCandidateTracks(sides: [
            MappingFixtures.flatSide(runs)
        ])
        fake.candidates.deliver(candidate, for: ImportPaneFixture.key)
    }

    /// How a recorded call that sends `title` to the row of `run` ends: the
    /// row's id, the audio the row played and the change.
    private static func titleSent(
        _ title: String,
        to run: BridgeTrackTableRun
    ) -> String {
        let track = run.rows[0].track
        let change = BridgeTrackChange.title(title: title)
        return ", \(track.id), \(String(describing: track.file)), \(change)"
    }

    /// Core's answer to a change of a row that the draft no longer has: it
    /// refuses it.
    private static func refuseTrackChanges(on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, _ in
                guard case .changeTrack = command else {
                    throw ImportPaneFixture.unexpected(command)
                }
                throw BridgeError.Diagnostic(
                    category: .typedRowGone,
                    detail: "The draft has no such row."
                )
            }
        }
    }

    /// Core takes a change of a row and answers nothing new.
    private static func takeTrackChanges(on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                guard case .changeTrack = command else {
                    throw ImportPaneFixture.unexpected(command)
                }
                return candidate
            }
        }
    }
}
