import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person renames the library while other things happen around the sheet: a
/// save that answers, and a pause between sides.
extension SheetCancelInteractionTests {
    @Test("A saved new name shows in File ▸ Open Library")
    func renameReadsTheLibrariesAgain() async throws {
        try await Self.withRenamableLibrary { run, delegate in
            try await run.withKeyFocus {
                try run.choose("Rename Library…", in: "File")
                let sheet = try await run.openSheet()
                try await run.type(
                    "Renamed",
                    intoFieldOf: sheet,
                    named: "New name"
                )
                let reads = run.calls("listLibraries").count
                let rename = try await run.layerControl(
                    named: "Rename",
                    "the sheet's Rename"
                )
                run.app.line.hold(call: "renameLibrary")
                try await run.checkBudget(.saveLibraryRename) {
                    try run.press(rename)
                    try await run.settled("the rename to be asked for") {
                        run.calls("renameLibrary").count == 1
                    }
                    // Core lists the library by its new name once it has it.
                    run.app.host.libraries = [
                        .fake(name: "Renamed", isActive: true)
                    ]
                    #expect(run.app.line.handOnHeld(call: "renameLibrary"))
                    try await run.settled("Open Library to list the new name") {
                        run.window.attachedSheet == nil
                            && delegate.openLibraryMenu.menu.items
                                .contains { $0.title == "Renamed" }
                    }
                }
                #expect(run.calls("listLibraries").count == reads + 1)
            }
        }
    }

    @Test("The side pause card stays when a save closes the sheet under it")
    func theSidePauseCardStaysWhenASaveClosesTheSheetUnderIt() async throws {
        try await Self.withRenamableLibrary { run, _ in
            try await run.withKeyFocus {
                try await run.renameLibraryHeld(to: "Music")
                try await run.endSideA()

                #expect(run.app.line.handOnHeld(call: "renameLibrary"))
                try await run.settled("the save to close the sheet") {
                    run.window.attachedSheet == nil
                }
                try run.expectSidePauseCard()

                try await run.focus()
                try await run.checkInteraction(
                    .playFromSidePauseAfterSave,
                    on: run.app.line,
                    call: RecordedCall("resume")
                ) {
                    try run.press("Play")
                }
                #expect(try !run.lists(Self.sidePause.title()))
            }
        }
    }

    /// Rename Library opens once its read of the name answers, which can be
    /// after a side ended.
    @Test("A sheet over the side pause card stays when the pause ends")
    func aSheetOverTheSidePauseCardStaysWhenThePauseEnds() async throws {
        try await Self.withRenamableLibrary { run, _ in
            try await run.withKeyFocus {
                try await run.endSideA()
                try run.choose("Rename Library…", in: "File")
                let sheet = try await run.openSheet()

                try await run.checkBudget(.endSidePauseUnderRenameLibrary) {
                    run.app.handle.deliverPlayback(.fake(.stopped))
                    try await run.settled("the card to go with its pause") {
                        try !run.lists(Self.sidePause.title())
                    }
                }
                #expect(run.window.attachedSheet === sheet)
                let cancel = try run.listedControl(named: "Cancel", in: sheet)
                try run.window.closeSheet { try run.press(cancel) }
                try await run.settled("Rename Library to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    /// The pause between sides of the cases that end side A.
    fileprivate static let sidePause = BridgeSidePausePrompt(
        id: "side-pause",
        ended: .sided(sideLetter: "A"),
        countdown: nil
    )

    /// The main window of the running app over a library named Home, whose
    /// admin the person is.
    private static func withRenamableLibrary(
        _ body: (GridWindow, AppDelegate) async throws -> Void
    ) async throws {
        let handle = FakeAppHandle(albumRows: [])
        handle.fakeSettings.libraryName = "Home"
        handle.fakeSettings.deliverMembership(
            BridgeMembership(members: [], selfIsAdmin: true)
        )
        try await FakeApp.with(handle: handle) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await body(run, delegate)
            }
        }
    }
}

extension GridWindow {
    /// Core says side A ended, which asks the person what to do next, and
    /// returns once the card shows.
    fileprivate func endSideA() async throws {
        app.handle.deliverPlayback(
            .fake(
                .paused(
                    track: FakePlaybackState.track("Quiet Song"),
                    reason: .sideEnded(
                        prompt: SheetCancelInteractionTests.sidePause
                    )
                )
            )
        )
        try await settled("the side pause card to show") {
            try lists(SheetCancelInteractionTests.sidePause.title())
        }
    }

    fileprivate func expectSidePauseCard() throws {
        #expect(try lists(SheetCancelInteractionTests.sidePause.title()))
    }
}
