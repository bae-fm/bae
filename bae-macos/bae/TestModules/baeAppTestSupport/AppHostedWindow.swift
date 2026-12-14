import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import Observation
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// A view hosted in a window past the displays, in the started bae: it
/// reads the app's own stores over the library the run's fixture wrote. The
/// tests of a run share those stores, so each runs alone (`GridHost.alone`).
@MainActor
enum AppHostedWindow {
    /// What a hosted view draws with, beside the app's stores.
    enum Surroundings {
        /// Only what the app installs for its windows
        /// (`AppService.installEnvironment`).
        case stores
        /// Also what the primary window installs for its views: its window
        /// background, and its shell actions (Settings, the Storage Manager,
        /// the bug reporter) as the preview ones, which write a log line in
        /// place of opening a window.
        case mainWindow
    }

    /// `view` in `surroundings`, framed to `size` and hosted for the length
    /// of `body`, as `SnapshotTestSupport.withHostedWindow` hosts it.
    static func with<Value>(
        _ view: some View,
        in surroundings: Surroundings,
        size: NSSize,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, NSHostingView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            let service = try await GridHost.service()
            return try await SnapshotTestSupport.withHostedWindow(
                installed(view, in: surroundings, over: service),
                size: size,
                file: file,
                line: line,
                body
            )
        }
    }

    /// `view` inside `surroundings` over the stores of `service`.
    static func installed(
        _ view: some View,
        in surroundings: Surroundings,
        over service: bae.AppService
    ) -> AnyView {
        // A view the window hosts apart from its own tree draws with what
        // the layer environment installs, as in the app's window.
        switch surroundings {
        case .stores:
            AnyView(
                service.installEnvironment(view)
                    .layerEnvironment { service.installEnvironment($0) }
            )
        case .mainWindow:
            AnyView(
                service.installEnvironment(view)
                    .mainWindowPreviewEnvironment()
                    .windowBackground()
                    .layerEnvironment {
                        service.installEnvironment($0)
                            .mainWindowPreviewEnvironment()
                    }
            )
        }
    }

    /// Moves `window` onto the virtual display, whose frames a wait for the
    /// app to settle reads.
    static func putOnDisplay(_ window: NSWindow) async throws {
        let display = try await GridHost.display()
        let area = try display.visibleFrame()
        window.setFrameTopLeftPoint(NSPoint(x: area.minX, y: area.maxY))
    }

    /// The id of the library's first album's primary release, once the
    /// album list has its first row.
    static func firstReleaseId() async throws -> String {
        let target = try await GridHost.library()
        let albums = target.libraryBrowseSession.albums
        try await Wait.until("the album list to load its first row") {
            albums.list?.row(at: 0) != nil
        }
        guard let row = albums.list?.row(at: 0) else {
            preconditionFailure("the first row arrived")
        }
        return row.album.primaryReleaseId
    }

    /// The app's own `Store`, as its windows read it.
    static func store<Store: AnyObject & Observable>(
        _ type: Store.Type
    ) async throws -> Store {
        try await GridHost.alone {
            try await read(
                in: GridHost.service(),
                what: "the \(type) to be read"
            ) { found in AppStoreProbe<Store>(found: found) }
        }
    }

    /// What `probe` reads from the environment `service` installs, once its
    /// window has drawn it. Throws `Wait.Overdue` naming `what` when the
    /// probe reads nothing.
    static func read<Value>(
        in service: bae.AppService,
        what: String,
        probe: (@escaping (Value) -> Void) -> some View
    ) async throws -> Value {
        let read = Recorded<Value?>(nil)
        try await SnapshotTestSupport.withHostedWindow(
            service.installEnvironment(
                probe { value in read.change { $0 = value } }
            ),
            size: NSSize(width: 10, height: 10)
        ) { _, _ in
            try await Wait.until(what) { read.value != nil }
        }
        guard let value = read.value else {
            preconditionFailure("the probe read a value")
        }
        return value
    }
}

/// Reads the store of type `Store` from the environment the app installs,
/// for a test that builds a value of its own from it.
@MainActor
private struct AppStoreProbe<Store: AnyObject & Observable>: View {
    @Environment(Store.self)
    private var store
    let found: (Store) -> Void

    var body: some View {
        Color.clear.onAppear { found(store) }
    }
}
