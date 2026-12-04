import AppKit
import Observation
import SwiftUI
import Testing

@testable import bae

/// A view hosted in a window past the displays, in the started bae: it
/// reads the app's own stores, which the app installs for its windows
/// (`AppService.installEnvironment`), over the library the run's fixture
/// wrote. The tests share those stores, so one runs at a time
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
            _ = try await GridHost.library()
            guard let service = GridHost.delegate.appService else {
                preconditionFailure("the library closed while a test began")
            }
            return try await SnapshotTestSupport.withHostedWindow(
                service.installEnvironment(view),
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
        var read: Store?
        try await open(
            AppStoreProbe<Store> { read = $0 },
            size: NSSize(width: 10, height: 10)
        ) { _, _ in
            try await Wait.until("the \(type) to be read") { read != nil }
        }
        guard let read else { preconditionFailure("the store was read") }
        return read
    }
}
