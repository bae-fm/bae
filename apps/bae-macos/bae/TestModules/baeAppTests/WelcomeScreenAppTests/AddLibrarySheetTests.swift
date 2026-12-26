import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// *New Library…* and *Enter Code…* of the File menu, in a sheet over the
/// open library's window and on the first screen.
@MainActor
@Suite("Adding a library from the File menu", .serialized)
struct AddLibrarySheetTests {
    private static let library = BridgeLibrary.fake(
        name: "Home library",
        state: .openable(
            storage: .s3(
                bucket: "household-music",
                region: "us-west-2",
                endpoint: nil,
                profile: nil
            )
        ),
        isActive: true
    )
    private static let codePrompt =
        "Enter your restore code, or an invite to a library."

    @Test("Escape closes the Add library sheet over the open library")
    func aCancelledSheetStaysClosed() async throws {
        try await Self.withOpenLibrary { welcome in
            try await welcome.withKeyFocus {
                let sheet = try await Self.openSheet(welcome, "New Library…")
                try await welcome.count(.addLibrary(.cancelSheet)) {
                    try welcome.window.closeSheet {
                        try HostedInput.dispatch(.escape, in: sheet)
                    }
                } until: {
                    welcome.window.attachedSheet == nil
                }
            }
            #expect(welcome.app.libraryIsOpen)
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Enter Code… over an open library opens the sheet at Enter code")
    func enterCodeOverAnOpenLibraryStartsInTheSheet() async throws {
        try await Self.withOpenLibrary { welcome in
            try await welcome.withKeyFocus {
                try await welcome.count(.addLibrary(.openCodeEntryOverLibrary))
                {
                    try await welcome.app.chooseInFileMenu("Enter Code…")
                } until: {
                    welcome.window.attachedSheet?.attachedSheet != nil
                }
                try Self.expectCodePrompt(
                    in: #require(welcome.window.attachedSheet?.attachedSheet)
                )
            }
        }
    }

    @Test("Enter Code… with no library open shows Enter code")
    func enterCodeWithNoLibraryOpenStartsInTheWelcome() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.count(.addLibrary(.openCodeEntryFromMenu)) {
                    try await welcome.app.chooseInFileMenu("Enter Code…")
                } until: {
                    welcome.window.attachedSheet != nil
                }
                try Self.expectCodePrompt(
                    in: #require(welcome.window.attachedSheet)
                )
                // A choice from the menu would discard the step that shows.
                #expect(try await !welcome.app.isOnInFileMenu("New Library…"))
            }
        }
    }

    @Test(
        "Enter Code… with the window closed opens it at Enter code",
        AppHost.foreground
    )
    func enterCodeWithTheWindowClosedOpensItThere() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            let closed = welcome.window
            closed.close()
            try await welcome.count(.addLibrary(.openCodeEntryWithWindowClosed))
            {
                try await welcome.app.chooseInFileMenu("Enter Code…")
            } until: {
                welcome.window !== closed
                    && welcome.window.attachedSheet != nil
            }
            try Self.expectCodePrompt(
                in: #require(welcome.window.attachedSheet)
            )
        }
    }

    @Test("A library created in the sheet opens in place of the open one")
    func newLibraryOverAnOpenLibraryShowsTheNewLibrarysEmptyGrid()
        async throws
    {
        try await Self.withOpenLibrary { welcome in
            try await welcome.withKeyFocus {
                try await Self.openSheet(welcome, "New Library…")
                try welcome.press("Add library…", role: "AXPopUpButton")
                try await welcome.settle { !OpenMenu.titles().isEmpty }
                try OpenMenu.press("Create new library…")
                try await welcome.settle()
                try welcome.type("Nora")
                try await welcome.settle()
                try await welcome.count(.addLibrary(.createFromSheet)) {
                    try welcome.press("Create")
                } until: {
                    welcome.window.attachedSheet == nil
                        && welcome.app.libraryIsOpen
                }
            }
            #expect(welcome.calls("openOpenedLibrary") == ["true"])
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("The sheet offers no removal of the open library")
    func theSheetOffersNoRemovalOfTheOpenLibrary() async throws {
        try await Self.withOpenLibrary { welcome in
            try await welcome.withKeyFocus {
                try await Self.openSheet(welcome, "New Library…")
                try await welcome.count(.addLibrary(.openLibraryMenuInSheet)) {
                    try await welcome.openLibraryMenu()
                }
                #expect(OpenMenu.titles() == ["Details…", "Remove…"])
                #expect(
                    OpenMenu.line("Details…")?.isAccessibilityEnabled() == true
                )
                #expect(
                    OpenMenu.line("Remove…")?.isAccessibilityEnabled() == false
                )
                try HostedMenus.close()
            }
        }
    }

    /// The primary window with the library open, opened from the first
    /// screen's list.
    private static func withOpenLibrary(
        _ body: (WelcomeWindow) async throws -> Void
    ) async throws {
        try await WelcomeWindow.with(libraries: [library]) { welcome in
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(library.title)
                try await welcome.settle { welcome.app.libraryIsOpen }
            }
            try await body(welcome)
        }
    }

    /// Chooses `line` of the File menu and returns the sheet it opens.
    @discardableResult
    private static func openSheet(
        _ welcome: WelcomeWindow,
        _ line: String
    ) async throws -> NSWindow {
        try await welcome.app.chooseInFileMenu(line)
        try await welcome.settle {
            welcome.window.attachedSheet?.isKeyWindow == true
        }
        return try #require(welcome.window.attachedSheet)
    }

    private static func expectCodePrompt(in sheet: NSWindow) throws {
        let words = try AccessibilityTree.layerNodes(in: sheet)
            .flatMap(\.namesAndValueWords)
        #expect(words.contains(codePrompt), "\(words)")
    }
}
