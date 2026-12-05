import AppKit
import SwiftUI
import Testing

@testable import bae

/// A view hosted over the running app's own stores and core, on the library
/// the run's fixture wrote: the environment is the one the primary window
/// installs for its views, and the window's shell actions (Settings, the
/// Storage Manager, the bug reporter) are the preview ones, which write a
/// log line in place of opening a window.
///
/// The tests of a run share the app's stores, so each runs alone
/// (`GridHost.alone`).
@MainActor
enum AppHostedWindow {
    /// The app's services, once the app has opened its library.
    static func service() async throws -> AppService {
        _ = try await GridHost.library()
        guard let service = GridHost.delegate.appService else {
            preconditionFailure("the library closed while a test began")
        }
        return service
    }

    /// `view` with the app's stores, framed to `size` and hosted for the
    /// length of `body`, as `SnapshotTestSupport.withHostedWindow` hosts it.
    static func with<Value>(
        _ view: some View,
        size: NSSize,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, NSHostingView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            let service = try await service()
            return try await SnapshotTestSupport.withHostedWindow(
                installed(view, in: service),
                size: size,
                file: file,
                line: line,
                body
            )
        }
    }

    /// `view` inside the app's environment.
    static func installed(_ view: some View, in service: AppService) -> AnyView
    {
        AnyView(
            service.installEnvironment(view)
                .mainWindowPreviewEnvironment()
                .windowBackground()
        )
    }
}

/// The stores the app installs in its views' environment, read the way a
/// view reads them.
@MainActor
struct AppStores {
    let importStore: ImportStore
    let uiStore: UiStore
    let importer: Importer
    let importList: ImportListSlot

    /// What `service` installs, read inside `GridHost.alone`.
    static func read(from service: AppService) async throws -> AppStores {
        AppStores(
            importStore: try await AppHostedView.store(
                ImportStore.self,
                in: service
            ),
            uiStore: try await AppHostedView.store(UiStore.self, in: service),
            importer: try await AppHostedView.store(
                Importer.self,
                in: service
            ),
            importList: try await AppHostedView.store(
                ImportListSlot.self,
                in: service
            )
        )
    }
}
