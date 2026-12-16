import BaeKit
import FakeCore
import SwiftUI
import XCTest

@testable import IosServices
@testable import IosSession

extension HostedScreen {
    /// A screen over the open library's services and session alerts.
    static func fakeView(
        _ root: some View,
        in library: FakeLibrary,
        for test: XCTestCase
    ) async throws -> HostedScreen {
        try await shown(
            library.service.installEnvironment(root.overlay { SessionAlertContainer() }),
            fake: library.line,
            installed: { AnyView(HostedApp.installed($0, over: library.host)) },
            for: test
        )
    }

    /// The open library over the fake core with `route`'s screen pushed over
    /// its grid, once the screen shows `query`; closed when `test` ends.
    static func fakeLibrary(
        _ library: FakeLibrary,
        opening route: LibraryRoute,
        showing query: HostedQuery,
        for test: XCTestCase
    ) async throws -> HostedScreen {
        let screen = try await shown(
            LibraryOpenScreen(
                service: library.service,
                animatesFullPlayer: false,
                opening: [route]
            ),
            fake: library.line,
            installed: { AnyView(HostedApp.installed($0, over: library.host)) },
            for: test
        )
        try await screen.untilSettled("\(query) to show") {
            screen.find(query) != nil
        }
        try await screen.untilSettled()
        return screen
    }
}
