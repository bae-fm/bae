import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person types in the name field of a sheet in a window of the running
/// app, cancels the sheet, and then gives the keys to the search field, which
/// ends the editing of the closed sheet's field.
@MainActor
@Suite("Cancelling a sheet with a name field", .serialized)
struct SheetCancelInteractionTests {
    @Test("A cancelled Rename Library sheet stays closed")
    func renameLibraryStaysClosed() async throws {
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
                try await run.withKeyFocus {
                    try run.choose("Rename Library…", in: "File")
                    try await run.editAndCancelNameSheet(.cancelLibraryRename)

                    try await run.focusSearchField()
                    try await run.settled()
                    #expect(delegate.renameLibrarySheet == nil)
                    #expect(run.window.attachedSheet == nil)
                }
            }
        }
    }

    @Test("A cancelled Edit playlist sheet stays closed")
    func editPlaylistStaysClosed() async throws {
        let playlist = FakePlaylistState.Playlist(
            id: "rainy-days",
            name: "Rainy days"
        )
        let handle = FakeAppHandle(
            albumRows: [],
            playlists: FakePlaylistState(playlists: [playlist])
        )
        try await GridWindow.openFake(
            .landscape,
            handle: handle,
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.openPlaylist(playlist.id)
            try await run.settled("the playlist's page to show its menu") {
                try run.element(named: "Playlist options", as: .popUpButton)
                    != nil
            }
            let options = run.frame(
                of: try run.control("Playlist options", as: .popUpButton)
            )
            try await run.withKeyFocus {
                try await run.choose(
                    "Edit playlist…",
                    fromMenuAt: CGPoint(x: options.midX, y: options.midY)
                )
                try await run.editAndCancelNameSheet(.cancelPlaylistEdit)

                try await run.focusSearchField()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)
            }
        }
    }
}

extension GridWindow {
    /// Types a character in the name field of the sheet that opens on the
    /// window, cancels the sheet with Escape, and returns once it has closed.
    fileprivate func editAndCancelNameSheet(
        _ interaction: baeWorkBudgets.Interaction
    ) async throws {
        try await settled("the sheet to open") {
            window.attachedSheet != nil
        }
        let sheet = try #require(window.attachedSheet)
        try await focus(sheet)
        try await settled("the sheet's name field to take the keys") {
            (sheet.firstResponder as? NSTextView)?.isFieldEditor == true
        }
        let editor = try #require(sheet.firstResponder as? NSTextView)
        editor.insertText("x", replacementRange: editor.selectedRange())
        try await settled()
        let content = try #require(sheet.contentView)
        try await interact(interaction) {
            #expect(try HostedInput.keyEquivalent(.escape, in: content))
            try await settled("the sheet to close") {
                window.attachedSheet == nil
            }
        } check: {
            #expect(window.attachedSheet == nil)
        }
    }
}
