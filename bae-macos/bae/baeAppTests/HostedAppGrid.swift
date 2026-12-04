import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

extension HostedAlbumGrid {
    /// The ids of the library's albums in the order the grid lists them, as
    /// core reads them.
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
        session.start()
        try await Wait.until("the library's albums to be listed", within: 20) {
            session.albums.shown != nil
        }
        let source = try #require(session.albums.shown)
        await source.list.waitForAnswers()
        let view = AnyView(
            grid(source, session.albumGrid)
                .layerEnvironment { app.installEnvironment($0) }
        )
        let frame = NSRect(x: 0, y: 0, width: 1180, height: 720)
        let host = NSHostingView(rootView: view)
        host.frame = frame
        let window = NSWindow(
            contentRect: frame,
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.contentView = host
        window.orderFront(nil)
        let hosted = HostedAlbumGrid(
            window: window,
            host: host,
            uiStore: target.uiStore,
            // The real list reports no count of its reads: its own wait
            // for them is `waitForAnswers`.
            answers: UnansweredCount()
        )
        try await hosted.settle()
        return hosted
    }

    /// Closes the window and puts the session's view state back.
    func closeInApp(target: MainAppMenuTarget) async {
        window.close()
        window.contentView = nil
        uiStore.selectAlbum(nil)
        let session = target.libraryBrowseSession
        session.albumSelection.clear()
        session.startGridFromNothing()
        do {
            try await Wait.nextIdle(
                before: ContinuousClock.now.advanced(by: .seconds(5)),
                file: #filePath,
                line: #line
            )
        }
        catch {
            Issue.record(error, "the closed grid's views did not go within 5 s")
        }
    }
}
