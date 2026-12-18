import LibraryScreen
import MacServices

@testable import bae
@testable import baeAppHost

extension GridLibraryFixture {
    /// Opens the Library screen alone over the fixture's library, showing
    /// `mode`, and runs `body` once the window has settled.
    static func openLibrary<Result>(
        showing mode: LibraryBrowserMode,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await FakeApp.with(handle: handle(albums: albums)) { app in
            app.service.mainAppMenuTarget.uiStore.setLibraryBrowserMode(mode)
            return try await HarnessWindow.open(on: app) {
                LibraryView()
            } _: { run in
                try await body(run)
            }
        }
    }
}
