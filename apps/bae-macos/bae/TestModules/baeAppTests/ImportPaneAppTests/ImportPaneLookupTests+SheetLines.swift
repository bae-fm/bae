import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// The pop-up that binds a FILE line of the folder's CUE sheet to an audio
/// file. Spec §3.6.
extension ImportPaneLookupTests {
    /// Core offers the folder's audio file to each FILE line.
    static func answerSheetLines(on fake: FakeImport) {
        fake.candidates.sheetLineOptions.change {
            $0 = { _, _ in
                BridgeSheetLineOptions(options: [
                    BridgeSheetBindingOption(
                        fileId: MappingFixtures.containerId,
                        name: MappingFixtures.containerId,
                        offer: .offered
                    )
                ])
            }
        }
    }

    /// Opens the pop-up of the sheet's FILE line, and returns once it lists
    /// the folder's audio file.
    static func openAudioMenu(in run: HarnessWindow) async throws {
        try run.click(at: run.middle(of: "Audio file", as: .popUpButton))
        try await run.settled("the pop-up to list the audio file") {
            OpenMenu.line(MappingFixtures.containerId) != nil
        }
    }

    @Test(
        "The pop-up of a FILE line reads the files the line can play from as it opens, and ends the read as it closes"
    )
    func theAudioPopUpReadsItsChoicesAsItOpens() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerSheetLines(on: fake)
        } _: { run in
            let opened = "import.subscribeSheetLineChoices"
            #expect(run.calls(opened).isEmpty, "the pane reads no choices")
            try await run.withKeyFocus {
                try await Self.openAudioMenu(in: run)
                #expect(run.calls(opened).count == 1)
                #expect(run.calls("sheetLineChoices.setId").count == 1)

                try HostedInput.dispatch(.escape, in: run.window)
                try await run.settled()
                #expect(OpenMenu.lines() == nil)

                // A read that ended answers no second menu, so this one
                // opens its own.
                try await Self.openAudioMenu(in: run)
                #expect(run.calls(opened).count == 2)
            }
        }
    }

    @Test(
        "Each FILE line's submenu reads its own files as it opens, on one read that moves between the lines"
    )
    func aLinesSubmenuReadsItsChoicesAsItOpens() async throws {
        let candidate = FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: MappingFixtures.unboundLinesTable,
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
        try await ImportPaneFixture.openInMainWindow(
            candidate: candidate
        ) { fake in
            fake.candidates.sheetLineOptions.change {
                $0 = { id, _ in
                    let name = "Audio of \(id.fileReference)"
                    return BridgeSheetLineOptions(options: [
                        BridgeSheetBindingOption(
                            fileId: name,
                            name: name,
                            offer: .offered
                        )
                    ])
                }
            }
        } _: { run in
            let opened = "import.subscribeSheetLineChoices"
            try await run.withKeyFocus {
                try run.click(
                    at: run.middle(of: "Audio file", as: .popUpButton)
                )
                try await run.settled("the pop-up to open") {
                    OpenMenu.lines() != nil
                }
                #expect(run.calls(opened).isEmpty, "no submenu is open")

                try HostedInput.dispatch(.downArrow, in: run.window)
                try HostedInput.dispatch(.rightArrow, in: run.window)
                try await run.settled("the first line's files") {
                    OpenMenu.line("Audio of First.wav") != nil
                }

                try HostedInput.dispatch(.leftArrow, in: run.window)
                try HostedInput.dispatch(.downArrow, in: run.window)
                try HostedInput.dispatch(.rightArrow, in: run.window)
                try await run.settled("the second line's files") {
                    OpenMenu.line("Audio of Second.wav") != nil
                }
                #expect(OpenMenu.line("Audio of First.wav") == nil)
                #expect(run.calls(opened).count == 1)
                #expect(run.calls("sheetLineChoices.setId").count == 2)
            }
        }
    }

    @Test(
        "The pop-up of a FILE line says that its read failed, and shows why"
    )
    func theAudioPopUpSaysThatItsReadFailed() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            fake.candidates.sheetLineOptions.change {
                $0 = { _, _ in
                    throw BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: "The choices cannot be read."
                    )
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try run.click(
                    at: run.middle(of: "Audio file", as: .popUpButton)
                )
                try await run.settled("the pop-up to offer the failure") {
                    OpenMenu.line("Details…") != nil
                }

                try OpenMenu.press("Details…")
                try await run.settled("the error to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(saying: "The choices cannot be read.")
            }
        }
    }
}
