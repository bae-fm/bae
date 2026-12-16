import FakeCore

@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeTestSupport

extension GridWindow {
    /// Opens a window of the person page tests over a fake core that lists the
    /// run library's albums and people (`FakePeopleState.runLibrary`), and
    /// runs `body` in it with the fake app, whose call log the test reads.
    static func openOnPeople(
        _ body: (GridWindow, FakeApp) async throws -> Void
    ) async throws {
        let albums = FakeAlbumPage.runLibrary()
        try await FakeApp.with(
            albums: albums,
            people: .runLibrary(albums: albums),
            cover: FakeAlbumPage.runCover
        ) { app in
            try await open(.landscape, on: app) { run in
                try await body(run, app)
            }
        }
    }
}
