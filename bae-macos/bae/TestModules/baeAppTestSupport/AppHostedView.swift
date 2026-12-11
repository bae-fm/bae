import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// A view hosted in a window past the displays, in the started bae: it
/// reads the app's own stores, which the app installs for its windows
/// (`AppService.installEnvironment`), over the library the run's fixture
/// wrote. The stores reach the views the window hosts apart from its tree
/// too, as the main window's host installs them for its layers. The tests share those stores, so one runs at a time
/// (`GridHost.alone`).
@MainActor
enum AppHostedView {
    /// Hosts `view` with the app's environment for the length of `body`.
    static func open<Content: View, Result>(
        _ view: Content,
        size: NSSize,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, NSView) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            let service = try await GridHost.service()
            return try await SnapshotTestSupport.withHostedWindow(
                service.installEnvironment(view)
                    .layerEnvironment { service.installEnvironment($0) },
                size: size,
                file: file,
                line: line
            ) { window, host in
                try await body(window, host)
            }
        }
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
}

/// Reads the store of type `Store` from the environment the app installs,
/// for a test that builds a value of its own from it.
@MainActor
struct AppStoreProbe<Store: AnyObject & Observable>: View {
    @Environment(Store.self)
    private var store
    let found: (Store) -> Void

    var body: some View {
        Color.clear.onAppear { found(store) }
    }
}

extension AppHostedView {
    /// The app's own `Store`, as its windows read it.
    static func store<Store: AnyObject & Observable>(
        _ type: Store.Type
    ) async throws -> Store {
        try await GridHost.alone {
            try await store(type, in: GridHost.service())
        }
    }

    /// The `Store` that `service` installs, read in a window of its own. It
    /// runs inside `GridHost.alone` already, so a caller there uses it.
    static func store<Store: AnyObject & Observable>(
        _ type: Store.Type,
        in service: bae.AppService
    ) async throws -> Store {
        try await read(in: service, what: "the \(type) to be read") {
            found in AppStoreProbe<Store>(found: found)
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
