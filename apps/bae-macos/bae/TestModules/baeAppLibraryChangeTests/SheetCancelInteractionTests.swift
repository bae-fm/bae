import AppKit
import BaeKit
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person types in the name field of a sheet in a window of the running
/// app, cancels the sheet, and then gives the keys to the search field, which
/// ends the editing of the closed sheet's field.
@MainActor
@Suite("Cancelling a sheet with a name field", .serialized)
struct SheetCancelInteractionTests {
    @Test("A cancelled Rename Library sheet stays closed")
    func renameLibraryStaysClosed() async throws {
        try await GridWindow.open(.landscape) { run in
            run.afterwards { AppHost.delegate.renameLibrarySheet = nil }
            // The sheet takes the Mac's key focus.
            try await run.withKeyFocus {
                AppHost.delegate.presentRenameLibrary()
                try await run.typeAndCancelNameSheet()

                try await run.focusSearchField()
                try await run.settled()
                #expect(AppHost.delegate.renameLibrarySheet == nil)
                #expect(run.window.attachedSheet == nil)
            }
        }
    }

    @Test("A cancelled Edit playlist sheet stays closed")
    func editPlaylistStaysClosed() async throws {
        try await GridWindow.open(.landscape) { run in
            let writes = run.target.library.playlistWrites
            let playlistId = try await writes.createOfPicked(
                .release,
                "Rainy days",
                .private,
                []
            )
            let uiStore = run.target.uiStore
            run.afterwards {
                uiStore.closePlaylist(playlistId)
                uiStore.selectSidePaneTab(.queue)
            }
            uiStore.openPlaylist(playlistId)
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
                try await run.typeAndCancelNameSheet()

                try await run.focusSearchField()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)
                try await writes.delete(playlistId)
            }
        }
    }
}

extension GridWindow {
    /// Types a character in the name field of the sheet that opens on the
    /// window, cancels the sheet with Escape, and returns once it has closed.
    fileprivate func typeAndCancelNameSheet() async throws {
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
        #expect(try HostedInput.keyEquivalent(.escape, in: content))
        try await settled("the sheet to close") {
            window.attachedSheet == nil
        }
    }
}
