import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeAppTestSupport
@testable import ShotsHarness
@testable import bae

extension HostedAlbumGrid {
    /// The ids of the library's albums in the order the grid lists them, as
    /// core reads them.
    static func albumIds(
        of target: MainAppMenuTarget,
        source: AlbumGridSource
    ) async throws -> [String] {
        let read = try target.library
            .albumList(source.sortCriteria, false)
            .view(0, 40).values
        let delivery = try await read.next()
        try await read.cancel()
        return delivery.rows.map(\.album.id)
    }

    /// The source the app's library session reads its albums from, once it
    /// has one.
    static func appSource(
        of target: MainAppMenuTarget
    ) async throws -> AlbumGridSource {
        let albums = target.libraryBrowseSession.albums
        try await Wait.until("the library's albums to be listed", within: 20) {
            albums.shown != nil
        }
        return try #require(albums.shown)
    }

    /// The library's album grid drawn by `grid` from the session's own list
    /// and grid state, in a 1180 by 720 window with the app's stores, as the
    /// library draws it. The caller runs inside `GridHost.alone`, and closes
    /// the window and puts the session back with `closeInApp`.
    static func hostInApp(
        app: bae.AppService,
        source: AlbumGridSource,
        grid: (AlbumGridSource, AlbumGridState) -> some View
    ) async throws -> HostedAlbumGrid {
        let target = app.mainAppMenuTarget
        let view = AnyView(
            grid(source, target.libraryBrowseSession.albumGrid)
                .layerEnvironment { app.installEnvironment($0) }
        )
        var hosted = show(view, uiStore: target.uiStore)
        hosted.core = app
        try await hosted.settle()
        return hosted
    }

    /// Closes the window and puts the session's view state back.
    func closeInApp(target: MainAppMenuTarget) async {
        window.close()
        window.contentView = nil
        await GridWindow.putBack(target)
    }
}
