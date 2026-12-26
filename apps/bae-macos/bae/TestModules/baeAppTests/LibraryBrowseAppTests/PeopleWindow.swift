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
    /// `row`. A test that names `artistPictures` gives them as the pictures
    /// the artist keeps, one that names `artistSources` gives them as what the
    /// linked sources answer for the artist, and one that names `sourceImage`
    /// gives the bytes of the sources' pictures. A test of the artist's
    /// editor gives its answers as `editor`, and one that needs other people
    /// changes them with `change`. The screen's debounced waits
    /// run on `debounceClock`. The test reads the fake's call log through
    /// `HarnessWindow.app`.
    static func open(
        _ mode: LibraryBrowserMode,
        listing row: String,
        artistPictures: [BridgePersonPicture]? = nil,
        artistSources: BridgePersonSourcePictures? = nil,
        sourceImage: Data? = nil,
        editor: FakePersonEditor? = nil,
        change: (inout FakePeopleState) -> Void = { _ in },
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await open(
            mode,
            handle: handle(
                artistPictures: artistPictures,
                artistSources: artistSources,
                sourceImage: sourceImage,
                editor: editor,
                change: change
            ),
            debounceClock: debounceClock
        ) { run in
            try await run.settled("the \(mode) list to show \(row)") {
                try run.element(named: row, as: .button) != nil
            }
            try await body(run)
        }
    }

    /// Opens the Library alone on the list of `mode` over `handle`, in the
    /// app's library window with its sheets, and runs `body` once the window
    /// holds it.
    static func open(
        _ mode: LibraryBrowserMode,
        handle: FakeAppHandle,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            handle: handle,
            prepare: {
                $0.service.mainAppMenuTarget.uiStore.setLibraryBrowserMode(mode)
            },
            debounceClock: debounceClock,
            configureWindow: { window in
                window.showOnlyWindowButtons()
                window.identifier = ErrorAlertWindow.main.identifier
            },
            screen: { LibraryView().sheetStack() },
            body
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

    /// The fake core that lists the run library's albums and people. A test
    /// that needs other people changes them with `change`, one whose lists
    /// depend on their sort gives their rows as `browseRows`, and one whose
    /// list reads fail gives `browseFailure`.
    static func handle(
        artistPictures: [BridgePersonPicture]? = nil,
        artistSources: BridgePersonSourcePictures? = nil,
        sourceImage: Data? = nil,
        editor: FakePersonEditor? = nil,
        change: (inout FakePeopleState) -> Void = { _ in },
        browseRows: (
            @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
        )? = nil,
        browseFailure: (@Sendable (BridgeAlbumsList) -> BridgeError?)? = nil
    ) -> FakeAppHandle {
        let albums = FakeAlbumPage.runLibrary()
        var people = FakePeopleState.runLibrary(albums: albums)
        // The run library's first person is the artist.
        if let artistPictures {
            people.persons[0].pictures = BridgePersonPictures(
                pictures: artistPictures,
                count: UInt32(artistPictures.count)
            )
        }
        if let artistSources {
            people.persons[0].sourcePictures = artistSources
        }
        change(&people)
        return FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            browseRows: browseRows,
            browseFailure: browseFailure,
            people: people,
            personEditor: editor ?? sourceImage.map(sourcesEditor),
            coverBytes: FakeAlbumPage.runCover
        )
    }

    /// An editor fixture that gives the sources' pictures the bytes `image`.
    /// Its head names a person whom no list has, so the artist's editor reads
    /// its texts and menus from the run library.
    private static func sourcesEditor(_ image: Data) -> FakePersonEditor {
        let head = BridgePersonHead(
            personId: "person-unlisted",
            name: "Unlisted",
            picture: nil,
            alsoKnownAs: nil,
            linked: [],
            unlinked: []
        )
        let menu = BridgeTextMenu(rows: [], unreachable: nil)
        return FakePersonEditor(
            text: { _ in preconditionFailure("no editor reads this person") },
            sourceMenus: BridgePersonSourceMenus(
                name: menu,
                bio: menu,
                links: BridgeLinksMenu(rows: [], unreachable: nil)
            ),
            sourceImage: image,
            catalog: [:],
            editedHead: head,
            linkedHead: head,
            mergedHead: head
        )
    }
}
