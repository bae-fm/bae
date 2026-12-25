import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Core reads the artwork of an import through the analyzer that the app gives
/// each library it opens.
@MainActor
@Suite("Artwork analyzer", .serialized)
struct ArtworkScanTests {
    private static let second = "Second library"

    @Test("Each library that opens gets one artwork analyzer")
    func registersOncePerLibrary() async throws {
        let host = FakeBridgeHost(libraries: [
            .fake(id: "first", name: "First library", isActive: true),
            .fake(id: "second", name: Self.second),
        ])
        let wiring = host.wiring()
        try await FakeWelcomeApp.with(
            host: host,
            wiring: wiring,
            scannerCamera: { _ in .unavailable },
            openLocalHandle: wiring.openHandle,
            launch: { $0.loadInitialState() },
            { app in
                try await Self.settle(app, over: host) { app.libraryIsOpen }
                let first = try #require(host.openedHandle.value)
                #expect(first.artworkAnalyzers.value.count == 1)

                try await asApplicationDelegate(app.delegate) {
                    let menu = app.delegate.openLibraryMenu.menu
                    let item = try #require(
                        menu.item(withTitle: Self.second),
                        "Open Library lists \(menu.items.map(\.title))"
                    )
                    app.counter.startInteraction()
                    menu.performActionForItem(at: menu.index(of: item))
                    try await Self.settle(app, over: host) {
                        app.delegate.appService?.libraryId == "second"
                    }
                    WorkBudgets.expectWithin(
                        .switchToListedLibrary,
                        counter: app.counter
                    )
                }

                let opened = try #require(host.openedHandle.value)
                #expect(opened !== first)
                #expect(opened.artworkAnalyzers.value.count == 1)
                #expect(first.artworkAnalyzers.value.count == 1)
            }
        )
    }

    private static func settle(
        _ app: FakeWelcomeApp,
        over host: FakeBridgeHost,
        until condition: @MainActor () throws -> Bool
    ) async throws {
        try await Wait.untilSettled(
            window: app.window,
            fake: host.line,
            condition,
            libraryChange: { app.libraryChange }
        )
    }
}
