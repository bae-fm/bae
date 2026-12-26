import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Picks that a change of the folder's audio cancels before core answers them,
/// and the picks and imports that follow. Spec §3.6.
extension ImportPaneLookupTests {
    @Test("A pick after the audio changed is sent while core owes the old one")
    func aPickAfterTheAudioChangedDoesNotWaitForTheCancelledOne()
        async throws
    {
        let call = PendingWrite.pickedPressing.call
        try await Self.withHeldPicks { run in
            try await Self.sendThePick(of: "6006-2", in: run)
            try Self.changeTheAudio(in: run)
            try await run.settled()
            let over = try await run.overBudget(
                .importPane(.pickOverCancelledPick),
                settling: "the pick to be sent",
                until: { run.calls(call).count == 2 }
            ) {
                try Self.pick("AL-1234", in: run)
            }
            try run.press("Back")
            try await run.settled()
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled()
            #expect(run.app.line.handOnHeld(call: call))
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            #expect(run.app.line.handOnHeld(call: call))
            try await run.settled("the import to be asked for") {
                run.calls("import.startImport").count == 1
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A pick waits for none of the picks cancelled before it")
    func aPickDoesNotWaitForThePicksCancelledBeforeIt() async throws {
        let call = PendingWrite.pickedPressing.call
        try await Self.withHeldPicks { run in
            try await Self.sendThePick(of: "6006-2", in: run)
            try Self.pick("AL-1234", in: run)
            try await run.settled()
            #expect(run.calls(call).count == 1)
            try Self.changeTheAudio(in: run)
            try await run.settled()
            let over = try await run.overBudget(
                .importPane(.pickOverCancelledPicks),
                settling: "the pick to be sent",
                until: { run.calls(call).count == 2 }
            ) {
                try Self.pick("6006-2", in: run)
            }
            // Core's late answer to the cancelled pick, then its answer to
            // the last one.
            #expect(run.app.line.handOnHeld(call: call))
            try await run.settled()
            #expect(run.app.line.handOnHeld(call: call))
            try await run.settled()
            #expect(run.window.attachedSheet == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import goes on when a change of the audio cancels its pick")
    func anImportGoesOnWhenTheAudioChangeCancelsItsPick() async throws {
        let pick = PendingWrite.pickedPressing
        try await Self.withPendingWrite(pick) { run in
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            let over = try await run.overBudget(
                .importPane(.importOverCancelledPick),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try Self.changeTheAudio(in: run)
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(run.app.line.handOnHeld(call: pick.call))
            try await run.settled()
            #expect(run.window.attachedSheet == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A newer pick is sent after core refuses the older one")
    func aNewerPickGoesAfterTheOlderOneCoreRefuses() async throws {
        let call = PendingWrite.pickedPressing.call
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withHeldPicks(refusing: "rel-aaa") { run in
            try await Self.sendThePick(of: "6006-2", in: run)
            try Self.pick("AL-1234", in: run)
            try await run.settled()
            #expect(run.calls(call).count == 1)
            let over = try await run.overBudget(
                .importPane(.sendPickAfterRefusedPick),
                settling: "the newer pick to be sent",
                until: { run.calls(call).count == 2 }
            ) {
                #expect(run.app.line.handOnHeld(call: call))
            }
            try await run.settled()
            #expect(run.window.attachedSheet == nil)
            #expect(
                try !run.windowWords()
                    .contains {
                        $0.contains(refusal.line)
                    }
            )
            #expect(run.app.line.handOnHeld(call: call))
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Lists a search's releases for the folder and runs `body` with core's
    /// answers to their picks held. Core refuses the pick of the release
    /// `refused`.
    private static func withHeldPicks(
        refusing refused: String? = nil,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: PendingWrite.pickedPressing.candidate
        ) { fake in
            answerPendingWrites(on: fake, refusing: false)
            if let refused { refusePick(of: refused, on: fake) }
        } _: { run in
            try await run.withKeyFocus {
                try await listReleases(in: run)
                run.app.line.hold(call: PendingWrite.pickedPressing.call)
                try await body(run)
            }
        }
    }

    /// Picks the pressing `catalogNumber` and waits until core is sent it.
    private static func sendThePick(
        of catalogNumber: String,
        in run: HarnessWindow
    ) async throws {
        try pick(catalogNumber, in: run)
        try await run.settled("the pick to be sent") {
            run.calls(PendingWrite.pickedPressing.call).count == 1
        }
    }

    private static func pick(
        _ catalogNumber: String,
        in run: HarnessWindow
    ) throws {
        try HostedInput.click(
            try pressing(catalogNumber, in: run),
            in: run.window
        )
    }

    /// The folder's head arrives with other audio files, which cancels the
    /// folder's pick.
    private static func changeTheAudio(in run: HarnessWindow) throws {
        let candidates = run.app.handle.fakeImport.candidates
        var candidate = try #require(
            candidates.candidates.value[ImportPaneFixture.key]
        )
        candidate.head.candidate.fileMetadataIdentity = "other-audio"
        candidates.deliver(candidate, for: ImportPaneFixture.key)
    }
}
