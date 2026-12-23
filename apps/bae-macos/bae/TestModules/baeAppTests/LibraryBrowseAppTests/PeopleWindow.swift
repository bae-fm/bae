import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import LibraryScreen
@testable import MacComponents
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// How a person-page test opens the Library over a fake core that lists the
/// run library's albums and people (`FakePeopleState.runLibrary`), where one
/// artist has every album and two composers have one work each.
@MainActor
enum PeopleWindow {
    /// Opens the Library alone on the list of `mode`, in the app's library
    /// window, whose alert shows the errors, with the sheets its pages
    /// present, and runs `body` once the list shows the person named
    /// `row`. A test that names `artistSources` gives them as what the linked
    /// sources answer for the artist. The test reads the fake's call log
    /// through `HarnessWindow.app`.
    static func open(
        _ mode: LibraryBrowserMode,
        listing row: String,
        artistSources: BridgePersonSourcePictures? = nil,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            handle: handle(artistSources: artistSources),
            prepare: {
                $0.service.mainAppMenuTarget.uiStore.setLibraryBrowserMode(mode)
            },
            configureWindow: { window in
                window.showOnlyWindowButtons()
                window.identifier = ErrorAlertWindow.main.identifier
            },
            screen: { LibraryView().sheetStack() },
            { run in
                try await run.settled("the \(mode) list to show \(row)") {
                    try run.element(named: row, as: .button) != nil
                }
                try await body(run)
            }
        )
    }

    /// Opens the Library alone on the album grid over the same fake core,
    /// for a test that reads what the grid draws, and runs `body` in it.
    static func openGrid(
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle(),
            body
        )
    }

    /// The fake core that lists the run library's albums and people.
    static func handle(artistSources: BridgePersonSourcePictures? = nil)
        -> FakeAppHandle
    {
        let albums = FakeAlbumPage.runLibrary()
        var people = FakePeopleState.runLibrary(albums: albums)
        if let artistSources {
            // The run library's first person is the artist.
            people.persons[0].sourcePictures = artistSources
        }
        return FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            people: people,
            coverBytes: FakeAlbumPage.runCover
        )
    }
}
