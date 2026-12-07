import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

extension HostedAlbumGrid {
    /// The ids of the library's first 40 albums in the order the grid lists
    /// them, as core reads them.
    static func albumIds(of target: MainAppMenuTarget) async throws -> [String]
    {
        let session = target.libraryBrowseSession
        let read = try target.library
            .albumList(session.albums.sortCriteria, false)
            .view(0, 40).values
        let delivery = try await read.next()
        try await read.cancel()
        return delivery.rows.map(\.album.id)
    }

    /// The list the app's library session reads its albums from, once it
    /// has one.
    static func appList(of target: MainAppMenuTarget) async throws -> AlbumList
    {
        let session = target.libraryBrowseSession
        try await Wait.until("the library's albums to be listed", within: 20) {
            session.albums.shown != nil
        }
        return try #require(session.albums.shown).list
    }

    /// The library's album grid drawn by `grid` from the session's own list
    /// and grid state, in a 1180 by 720 window with the app's stores, as the
    /// library draws it. The caller runs inside `GridHost.alone`, and closes
    /// the window and puts the session back with `closeInApp`.
    static func hostInApp(
        target: MainAppMenuTarget,
        grid: (AlbumGridSource, AlbumGridState) -> some View
    ) async throws -> HostedAlbumGrid {
        guard let app = GridHost.delegate.appService else {
            preconditionFailure("the library closed while a test began")
        }
        let session = target.libraryBrowseSession
        try await Wait.until("the library's albums to be listed", within: 20) {
            session.albums.shown != nil
        }
        let source = try #require(session.albums.shown)
        let view = AnyView(
            grid(source, session.albumGrid)
                .layerEnvironment { app.installEnvironment($0) }
        )
        let hosted = show(
            view,
            uiStore: target.uiStore,
            // The real list reports no count of its reads: `settleAnswered`
            // waits for them.
            answers: UnansweredCount()
        )
        try await hosted.settleAnswered(source.list)
        return hosted
    }

    /// `settle`, after the reads the app's list opened last have answered.
    func settleAnswered(_ list: AlbumList) async throws {
        await list.waitForAnswers()
        try await settle()
    }

    /// Closes the window and puts the session's view state back.
    func closeInApp(target: MainAppMenuTarget) async {
        window.close()
        window.contentView = nil
        await GridWindow.putBack(target)
    }
}
