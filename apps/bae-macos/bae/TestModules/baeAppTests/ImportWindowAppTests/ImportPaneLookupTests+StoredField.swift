import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Import* pressed while the field with the focus has text that core has yet
/// to store. Spec §3.6.
extension ImportPaneLookupTests {
    private nonisolated static let importStep = BridgeImportStep.preparing(
        step: .validatingSourceFiles
    )
    nonisolated static let titleRefusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The title cannot be stored."
    )

    @Test("Import waits for the typed album title to be stored")
    func anImportWaitsForTheFieldToBeStored() async throws {
        try await Self.withTypedTitle { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.importOverTypedTitle),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls("import.setCandidateEditField").count == 1
                }
                #expect(run.calls("import.startImport").isEmpty)
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.setCandidateEditField"
                    )
                )
            }
            #expect(run.calls("import.setCandidateEditField").count == 1)
            #expect(try run.lists(Self.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import starts nothing when the typed album title is refused")
    func anImportWhoseFieldIsNotStoredSendsNothing() async throws {
        try await Self.withTypedTitle(refusingTitle: true) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.refuseImportOverTypedTitle),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls("import.setCandidateEditField").count == 1
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.setCandidateEditField"
                    )
                )
            }
            let alert = try #require(run.window.attachedSheet)
            let line = try #require(DisplayError(Self.titleRefusal)).line
            #expect(
                try run.alertWords(in: alert)
                    .contains {
                        $0.contains("Could not save that change: \(line)")
                    }
            )
            #expect(run.calls("import.startImport").isEmpty)
            HostedInput.press(try run.button("OK", of: alert))
            try await run.settled("the alert to close") {
                run.window.attachedSheet == nil
            }
            // The field keeps the text core refused.
            #expect(
                try Self.field(
                    "Album title",
                    shows: "Edited Album Title",
                    in: run
                )
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second Import while the title is stored imports once")
    func aSecondPressWhileTheFieldIsStoredImportsOnce() async throws {
        try await Self.withTypedTitle { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.importTwiceOverTypedTitle),
                settling: "the import to be asked for",
                until: { !run.calls("import.startImport").isEmpty }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls("import.setCandidateEditField").count == 1
                }
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.setCandidateEditField"
                    )
                )
            }
            #expect(run.calls("import.startImport").count == 1)
            #expect(try run.lists(Self.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Types a new album title, whose field keeps the focus, then runs `body`
    /// with core's answer to the title's write held.
    private static func withTypedTitle(
        refusingTitle: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openInMainWindow { fake in
            storeTitleAndImport(on: fake, refusingTitle: refusingTitle)
        } _: { run in
            try await run.withKeyFocus {
                try await typeAlbumTitle("Edited Album Title", in: run)
                run.app.line.hold(call: "import.setCandidateEditField")
                try await body(run)
            }
        }
    }

    /// Opens the pane in the main window, which shows the app's alerts, with
    /// `prepare`'s answers on the fake. A pause in typing ends only when a
    /// caller advances `debounceClock`; until then a field sends its text only
    /// when a command or a focus change asks.
    static func openInMainWindow(
        debounceClock: ManualClock = ManualClock(),
        prepare: (FakeImport) -> Void,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: ImportPaneFixture.handle(prepare: prepare),
            minimumCardRows: 0,
            debounceClock: debounceClock
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await ImportPaneFixture.selectFolder(in: run)
            try await body(run)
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
                case .setEditField(.albumTitle, let value):
                    if refusingTitle { throw titleRefusal }
                    after.summary?.metadataDraft.albumTitle = value
                case .startImport:
                    after.head.importStatus = .importing(step: importStep)
                default:
                    throw unexpected(command)
                }
                return after
            }
        }
    }
}
