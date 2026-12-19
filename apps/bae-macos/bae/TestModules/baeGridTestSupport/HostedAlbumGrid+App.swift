import AppKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

extension HostedAlbumGrid {
    /// Shows the grid built by `grid` with the app's own list and stores.
    /// The caller reserves the window with `GridHost.alone` and closes it.
    static func hostInApp(
        _ app: FakeApp,
        openAlbumId: String?,
        grid: (AlbumGridSource, AlbumGridState) -> some View
    ) async throws -> HostedAlbumGrid {
        let target = app.service.mainAppMenuTarget
        let session = target.libraryBrowseSession
        try ForegroundTest.requireInactiveOutsideTurn()
        let placeholder = Self.show(
            AnyView(Color.clear),
            uiStore: target.uiStore
        )
        defer { placeholder.window.close() }
        try await Wait.untilSettled(
            "the fake grid's first rows",
            window: placeholder.window,
            fake: app.line,
            before: ContinuousClock.now.advanced(by: .seconds(15))
        ) {
            session.albums.shown != nil
        }
        let source = try #require(session.albums.shown)
        target.uiStore.selectAlbum(openAlbumId)
        let view = AnyView(
            grid(source, session.albumGrid)
                .layerEnvironment { app.service.installEnvironment($0) }
        )
        var hosted = show(view, uiStore: target.uiStore)
        hosted.line = app.line
        do {
            try await hosted.settle()
            return hosted
        }
        catch {
            hosted.window.close()
            hosted.window.contentView = nil
            throw error
        }
    }
}
