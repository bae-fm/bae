import XCTest

@testable import baeAppTestSupport

/// The host's calls: a library that the host creates opens, and the app shows
/// it.
final class NewLibrarySmokeTests: HostedTestCase {
    @MainActor
    func testANewLibraryCreatedThroughTheHostOpensEmpty() async throws {
        let app = try HostedApp()
        let service = try await app.openNewLibrary(for: self)
        let screen = try await HostedScreen.library(service, in: app, for: self)
        _ = try await screen.element(.text("No albums yet"))
    }
}
