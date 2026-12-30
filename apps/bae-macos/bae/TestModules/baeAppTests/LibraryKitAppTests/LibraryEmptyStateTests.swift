import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A Library browser mode with nothing to show, in a window that shows that
/// state alone.
///
/// Spec, §2.3, *Loading states and empty library*.
@MainActor
@Suite("The empty Library")
struct LibraryEmptyStateTests {
    private static let importLine = "Import some music to get started"
    private static let importButton = "Import folder\u{2026}"
    private static let keyButton = "Add Discogs key\u{2026}"

    /// The read that counts the albums.
    private static let countRead = "AlbumsListCountSubscription"

    /// The albums mode's empty state.
    private static let albums = LibraryEmptyState(title: "No albums")

    private static let composers = LibraryEmptyState(
        title: "No composers",
        nothingCredited: "No composer credits in your library"
    )

    private static let artists = LibraryEmptyState(
        title: "No artists",
        nothingCredited: "No artist credits in your library"
    )

    private static func holdCount(_ app: FakeApp) {
        app.line.hold(read: countRead)
    }

    /// Gives the fake the preferences that a test changes.
    private static func changeablePreferences(_ app: FakeApp) {
        app.handle.fakeSettings.startWith(.fake())
    }

    private func open(
        _ state: LibraryEmptyState,
        albums: [FakeAlbumPage] = [],
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            handle: FakeAppHandle(
                albumRows: albums.map(\.appearance),
                albumPages: albums
            ),
            prepare: prepare,
            screen: { state },
            body
        )
    }

    @Test(
        "a library with no album shows its title, a line, Import folder and Add Discogs key"
    )
    func emptyLibraryOffersImportAndADiscogsKey() async throws {
        try await open(Self.albums) { run in
            let words = try run.windowWords()
            #expect(
                words == [
                    "No albums", Self.importLine, Self.importButton,
                    Self.keyButton,
                ]
            )
        }
    }

    @Test("VoiceOver reads the title, then the line under it")
    func aScreenReaderReadsTheEmptyLibrarysTitleAndDescription() async throws {
        try await open(Self.albums) { run in
            let texts = try run.texts().map(\.text)
            #expect(texts == ["No albums", Self.importLine])
        }
    }

    @Test("Import folder opens the folder picker")
    func importFolderPresentsTheFolderPicker() async throws {
        try await open(Self.albums) { run in
            try await run.interact(.importList(.chooseImportFolder)) {
                try run.press(Self.importButton)
            } check: {
                #expect(run.target.uiStore.isImportFolderPickerPresented)
            }
        }
    }

    @Test("Add Discogs key goes once Discogs can be used")
    func aUsableDiscogsTakesTheKeyButtonAway() async throws {
        try await open(
            Self.albums,
            prepare: Self.changeablePreferences
        ) { run in
            run.handle.fakeSettings.changeConfig {
                $0.discogsKeyNeeded = false
            }
            try await run.settled()

            let words = try run.windowWords()
            #expect(
                words == [
                    "No albums", Self.importLine, Self.importButton,
                ]
            )
        }
    }

    @Test(
        "a library with albums and no composer says so and offers no import"
    )
    func populatedLibrarySaysOnlyWhatIsNotCredited() async throws {
        try await open(
            Self.composers,
            albums: [FakeAlbumPage.album(number: 1, tracks: 1)]
        ) { run in
            #expect(run.session.albumTotal == 1)
            let words = try run.windowWords()
            #expect(words == ["No composer credits in your library"])
        }
    }

    @Test(
        "a change of the settings runs no body of the state that shows a title alone"
    )
    func aConfigChangeDrawsNothingWithoutButtons() async throws {
        try await open(
            Self.composers,
            albums: [FakeAlbumPage.album(number: 1, tracks: 1)],
            prepare: Self.changeablePreferences
        ) { run in
            try await run.counting(
                "a change of the settings",
                counter: run.viewWork
            ) {
                run.handle.fakeSettings.changeConfig {
                    $0.discogsKeyNeeded = false
                }
                try await run.settled()
            }

            #expect(!run.target.configStore.config.discogsKeyNeeded)
            for view in ["LibraryEmptyState", "AddDiscogsKeyButton"] {
                #expect(run.viewWork.work(of: view) == nil, "\(view) ran")
            }
        }
    }

    @Test("before core counted the albums the title shows alone")
    func uncountedLibraryShowsTheTitleAlone() async throws {
        try await open(Self.artists, prepare: Self.holdCount) { run in
            #expect(run.session.albumTotal == nil)
            let words = try run.windowWords()
            #expect(words == ["No artists"])

            #expect(run.app.line.handOn(read: Self.countRead))
            try await run.settled()

            let counted = try run.windowWords()
            #expect(
                counted == [
                    "No artists", Self.importLine, Self.importButton,
                    Self.keyButton,
                ]
            )
        }
    }
}
