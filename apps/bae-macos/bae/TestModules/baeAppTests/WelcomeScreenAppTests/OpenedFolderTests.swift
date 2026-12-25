import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport

/// The test's welcome window, which shares its name with the app's.
private typealias Welcome = baeWelcomeTestSupport.WelcomeWindow

/// What the app does with a folder that macOS opens with it, from Finder's
/// Open With or a drop on the Dock icon.
@MainActor
@Suite("Folders that macOS opens with the app")
struct OpenedFolderTests {
    private static let library = BridgeLibrary.fake(name: "Home library")

    @Test("a folder opened while a library opens is taken in once it is open")
    func folderWaitsForTheOpeningLibrary() async throws {
        try await Self.withFolder { folder in
            try await Welcome.with(libraries: [Self.library]) { welcome in
                let delegate = welcome.app.delegate
                delegate.openLocalLibrary(id: Self.library.id)
                delegate.application(NSApp, open: [folder])

                try await welcome.settle {
                    !welcome.calls("import.addWatchedFolder").isEmpty
                }
                #expect(welcome.app.libraryIsOpen)
                #expect(
                    welcome.calls("import.addWatchedFolder") == [
                        folder.pathBytes.base64EncodedString()
                    ]
                )
                #expect(welcome.window.attachedSheet == nil)
            }
        }
    }

    @Test(
        "folders opened while a library opens are added to it, and to no other"
    )
    func incomingFoldersUseCurrentLibrary() async throws {
        let other = BridgeLibrary.fake(id: "library-2", name: "Other library")
        try await Self.withFolders(["First", "Second"]) { folders in
            try await Welcome.with(libraries: [Self.library, other]) {
                welcome in
                let delegate = welcome.app.delegate
                delegate.openLocalLibrary(id: Self.library.id)
                delegate.application(NSApp, open: folders)
                // The library takes the folders in at once, in either order.
                let added = folders.map { $0.pathBytes.base64EncodedString() }
                    .sorted()

                try await welcome.settle {
                    welcome.calls("import.addWatchedFolder").count == 2
                }
                #expect(
                    welcome.calls("import.addWatchedFolder").sorted() == added
                )

                delegate.openLocalLibrary(id: other.id)
                try await welcome.settle {
                    delegate.appService?.libraryId == other.id
                }
                #expect(
                    welcome.calls("import.addWatchedFolder").sorted() == added
                )
            }
        }
    }

    @Test("a folder opened while a cancelled listing runs is reported")
    func incomingFoldersAreAnsweredAfterACancelledListing() async throws {
        try await Self.withFolder { folder in
            try await Welcome.with { welcome in
                let delegate = welcome.app.delegate
                welcome.host.listError.change { $0 = .Cancelled }
                // As the app is at launch, while it lists the libraries.
                delegate.screen = .loading(.findingLibraries)
                try await Self.expectNoLibraryReported(by: welcome) {
                    delegate.loadInitialState()
                    delegate.application(NSApp, open: [folder])
                }
            }
        }
    }

    @Test("a folder opened while an opening fails is reported")
    func folderOfAFailedOpeningIsReported() async throws {
        let busy = BridgeOpenError.Failed(
            error: .Diagnostic(category: .databaseBusy, detail: "database busy")
        )
        try await Self.withFolder { folder in
            try await Welcome.with(libraries: [Self.library]) { welcome in
                welcome.host.openError.change { $0 = busy }
                let delegate = welcome.app.delegate
                try await Self.expectNoLibraryReported(by: welcome) {
                    delegate.openLocalLibrary(id: Self.library.id)
                    delegate.application(NSApp, open: [folder])
                }
            }
        }
    }

    @Test("a folder opened on the welcome screen is reported")
    func folderOnTheWelcomeIsReported() async throws {
        try await Self.withFolder { folder in
            try await Welcome.with { welcome in
                try await Self.expectNoLibraryReported(by: welcome) {
                    welcome.app.delegate.application(NSApp, open: [folder])
                }
            }
        }
    }

    @Test("a folder opened while the library closes is reported")
    func folderOfAClosingLibraryIsReported() async throws {
        try await Self.withFolder { folder in
            try await Welcome.with(libraries: [Self.library]) { welcome in
                let delegate = welcome.app.delegate
                delegate.openLocalLibrary(id: Self.library.id)
                try await welcome.settle { welcome.app.libraryIsOpen }

                try await Self.expectNoLibraryReported(by: welcome) {
                    delegate.closeLibrary()
                    delegate.application(NSApp, open: [folder])
                }
            }
        }
    }

    @Test("a failed close and a folder opened during it are both reported")
    func folderOfAFailedCloseIsReported() async throws {
        let busy = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "database busy"
        )
        try await Self.withFolder { folder in
            try await Welcome.with(libraries: [Self.library]) { welcome in
                let delegate = welcome.app.delegate
                delegate.openLocalLibrary(id: Self.library.id)
                try await welcome.settle { welcome.app.libraryIsOpen }
                let handle = try #require(welcome.host.openedHandle.value)
                handle.closeError.change { $0 = busy }

                try await welcome.withKeyFocus {
                    delegate.closeLibrary()
                    delegate.application(NSApp, open: [folder])
                    try await welcome.settle {
                        try Self.words(of: welcome)
                            .contains("No library open")
                    }
                    try welcome.press("OK")
                    try await welcome.settle {
                        try Self.words(of: welcome).contains("Error")
                    }
                }
                #expect(welcome.calls("import.addWatchedFolder").isEmpty)
            }
        }
    }

    /// Runs `open`, which leaves no library open for the folders it hands
    /// the app, and expects the alert that says so.
    private static func expectNoLibraryReported(
        by welcome: Welcome,
        _ open: () -> Void
    ) async throws {
        try await welcome.withKeyFocus {
            open()
            try await welcome.settle { welcome.window.attachedSheet != nil }
            let words = try Self.words(of: welcome)
            #expect(words.contains("No library open"))
            #expect(
                words.contains("Open a library, then add the folder again.")
            )
        }
        #expect(!welcome.app.libraryIsOpen)
        #expect(welcome.calls("import.addWatchedFolder").isEmpty)
    }

    /// The words the welcome window and its alerts show. An alert keeps its
    /// last two words on one line, with a no-break space between them.
    private static func words(of welcome: Welcome) throws -> [String] {
        try welcome.words()
            .map { $0.replacingOccurrences(of: "\u{00A0}", with: " ") }
    }

    private static func withFolder(
        _ body: (URL) async throws -> Void
    ) async throws {
        try await withFolders(["Album"]) { try await body($0[0]) }
    }

    /// Runs `body` with a new folder of each of `names`.
    private static func withFolders(
        _ names: [String],
        _ body: ([URL]) async throws -> Void
    ) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
        let folders = names.map { root.appendingPathComponent($0) }
        for folder in folders {
            try FileManager.default.createDirectory(
                at: folder,
                withIntermediateDirectories: true
            )
        }
        defer { try? FileManager.default.removeItem(at: root) }
        try await body(folders)
    }
}
