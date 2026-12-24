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
    /// gives the bytes of the sources' pictures. The screen's debounced waits
    /// run on `debounceClock`. The test reads the fake's call log through
    /// `HarnessWindow.app`.
    static func open(
        _ mode: LibraryBrowserMode,
        listing row: String,
        artistPictures: [BridgePersonPicture]? = nil,
        artistSources: BridgePersonSourcePictures? = nil,
        sourceImage: Data? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            handle: handle(
                artistPictures: artistPictures,
                artistSources: artistSources,
                sourceImage: sourceImage
            ),
            prepare: {
                $0.service.mainAppMenuTarget.uiStore.setLibraryBrowserMode(mode)
            },
            debounceClock: debounceClock,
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
    static func handle(
        artistPictures: [BridgePersonPicture]? = nil,
        artistSources: BridgePersonSourcePictures? = nil,
        sourceImage: Data? = nil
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
        return FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            people: people,
            personEditor: sourceImage.map(sourcesEditor),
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
