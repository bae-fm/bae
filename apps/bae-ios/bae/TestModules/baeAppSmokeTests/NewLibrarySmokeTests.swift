import XCTest

@testable import baeAppTestSupport
@testable import IosSession

/// The host's calls: a library that the host creates opens, and the app shows
/// it.
final class NewLibrarySmokeTests: HostedTestCase {
    @MainActor
    func testANewLibraryCreatedThroughTheHostOpensEmpty() async throws {
        let service = try await HostedApp.openNewLibrary(for: self)
        let screen = try await HostedScreen.view(
            LibraryOpenScreen(service: service, animatesFullPlayer: false),
            for: self
        )
        _ = try await screen.element(.text("No albums yet"))
    }
}
