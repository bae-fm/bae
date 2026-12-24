import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// *Import* pressed while the field with the focus has text that core has yet
/// to store. Spec §3.6.
extension ImportPaneLookupTests {
    @Test("Import waits for the typed album title to be stored")
    func anImportWaitsForTheFieldToBeStored() async throws {
        try await Self.pressImportOverTypedTitle { run in
            #expect(run.calls("import.startImport").isEmpty)
            #expect(
                run.app.line.handOnHeld(call: "import.setCandidateEditField")
            )
            try await run.settled("the import to be asked for") {
                run.calls("import.startImport").count == 1
            }
            #expect(run.calls("import.setCandidateEditField").count == 1)
        }
    }

    @Test("Import starts nothing when the typed album title is refused")
    func anImportWhoseFieldIsNotStoredSendsNothing() async throws {
        try await Self.pressImportOverTypedTitle(refusingTitle: true) { run in
            #expect(
                run.app.line.handOnHeld(call: "import.setCandidateEditField")
            )
            try await run.settled("the refusal to be said") {
                !run.target.uiStore.alert.errors.isEmpty
            }
            #expect(run.calls("import.startImport").isEmpty)
            #expect(run.target.uiStore.alert.errors.count == 1)
        }
    }

    @Test("A second Import while the title is stored imports once")
    func aSecondPressWhileTheFieldIsStoredImportsOnce() async throws {
        try await Self.pressImportOverTypedTitle { run in
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled()
            #expect(
                run.app.line.handOnHeld(call: "import.setCandidateEditField")
            )
            try await run.settled("the import to be asked for") {
                !run.calls("import.startImport").isEmpty
            }
            #expect(run.calls("import.startImport").count == 1)
        }
    }

    /// Types a new album title and presses *Import* with the title's field
    /// still focused, then runs `body` while core has yet to answer the
    /// title's write.
    private static func pressImportOverTypedTitle(
        refusingTitle: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        // Never advanced, so the press asks for the write, not a pause.
        try await ImportPaneFixture.open(debounceClock: ManualClock()) { fake in
            storeTitleAndImport(on: fake, refusingTitle: refusingTitle)
        } _: { run in
            try await run.withKeyFocus {
                try await typeAlbumTitle("Edited Album Title", in: run)
                run.app.line.hold(call: "import.setCandidateEditField")
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled("the title to be sent") {
                    run.calls("import.setCandidateEditField").count == 1
                }
                try await body(run)
            }
        }
    }

    /// Core's answers to the album title's write and to the import.
    static func storeTitleAndImport(
        on fake: FakeImport,
        refusingTitle: Bool = false
    ) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .setEditField(.albumTitle, let value) where !refusingTitle:
                    after.summary?.metadataDraft.albumTitle = value
                case .startImport:
                    break
                default:
                    throw unexpected(command)
                }
                return after
            }
        }
    }
}
