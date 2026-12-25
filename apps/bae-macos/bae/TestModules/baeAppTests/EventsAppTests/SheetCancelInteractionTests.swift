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

    /// Spec, §9, *Across the apps*: closing a sheet does not stop a write the
    /// person started there, and a failure that arrives afterwards shows in
    /// an alert.
    @Test("A rename goes on after its library closes, and its failure shows")
    func renamingGoesOnAfterTheLibraryCloses() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let handle = FakeAppHandle(albumRows: [])
        handle.fakeSettings.libraryName = "Home"
        handle.fakeSettings.renameLibraryError.change { $0 = refusal }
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
                    try await run.renameLibraryHeld(to: "Music")
                    delegate.closeLibrary()
                    #expect(
                        delegate.renameLibrarySheet === nil,
                        "Rename Library stayed up while its library closed"
                    )
                    try await run.settled("the library to close") {
                        delegate.appService == nil
                            && run.window.attachedSheet == nil
                    }
                    #expect(run.app.line.handOnHeld(call: "renameLibrary"))
                    try await run.expectAlert(
                        "Save failed",
                        saying: try #require(DisplayError(refusal)).line
                    )
                }
            }
        }
    }

    @Test("Rename Library closes when another library opens in its place")
    func renameLibraryClosesWithAReplacedLibrary() async throws {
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
                    try await run.settled("the sheet to open") {
                        run.window.attachedSheet != nil
                    }
                    let over = try await run.overBudget(
                        .openALibraryUnderRenameLibrary
                    ) {
                        delegate.openLocalLibrary(id: "another-library")
                        try await run.settled("the other library to open") {
                            delegate.appService !== app.service
                                && delegate.appService != nil
                        }
                    }
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                    #expect(
                        run.window.attachedSheet == nil,
                        "The replaced library's Rename Library stayed up"
                    )
                    #expect(delegate.renameLibrarySheet == nil)
                    #expect(run.calls("closeLibrary").count == 1)
                }
            }
        }
    }

    /// Spec, §6.2: bae reads the list of libraries again when the open
    /// library takes a new name, such as one that a sync brings.
    @Test("A library name that a sync brings reads the libraries again")
    func aNameThatASyncBringsReadsTheLibrariesAgain() async throws {
        let handle = FakeAppHandle(albumRows: [])
        try await FakeApp.with(handle: handle) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                delegate.openLocalLibrary(id: "another-library")
                try await run.settled("the other library to open") {
                    delegate.appService !== app.service
                        && delegate.appService != nil
                }
                let reads = run.calls("listLibraries").count
                app.host.libraries = [
                    .fake(
                        id: "another-library",
                        name: "Synced",
                        isActive: true
                    )
                ]
                try #require(app.host.openedHandle.value)
                    .fakeSettings.takeLibraryName("Synced")
                try await run.settled("Open Library to list the new name") {
                    delegate.openLibraryMenu.menu.items
                        .contains { $0.title == "Synced" }
                }
                #expect(run.calls("listLibraries").count == reads + 1)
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
    /// Opens Rename Library, types `name` and presses **Rename**, and returns
    /// once core holds the rename, with the sheet's Cancel off.
    fileprivate func renameLibraryHeld(to name: String) async throws {
        try choose("Rename Library…", in: "File")
        try await settled("the sheet to open") {
            window.attachedSheet != nil
        }
        let sheet = try #require(window.attachedSheet)
        try await type(name, intoFieldOf: sheet, named: "New name")
        app.line.hold(call: "renameLibrary")
        let rename = try await layerControl(
            named: "Rename",
            "the sheet's Rename"
        )
        let over = try await overBudget(.leaving(.submitALibraryRename)) {
            try press(rename)
            try await settled("the rename to be asked for") {
                calls("renameLibrary").count == 1
            }
        }
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        #expect(
            try enabledLayerControl(named: "Cancel", in: sheet) == nil,
            "Cancel stayed on while the name saved"
        )
    }

    /// Waits for the app's alert, checks its `title` and that it says `line`,
    /// and presses its **OK**.
    fileprivate func expectAlert(
        _ title: String,
        saying line: String
    ) async throws {
        try await settled("the failure to show") {
            window.attachedSheet != nil
        }
        let alert = try #require(window.attachedSheet)
        let words = try alertWords(in: alert)
        #expect(words.contains { $0.contains(title) })
        #expect(words.contains { $0.contains(line) })
        HostedInput.press(try button("OK", of: alert))
        try await settled("the alert to close") {
            window.attachedSheet == nil
        }
    }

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
