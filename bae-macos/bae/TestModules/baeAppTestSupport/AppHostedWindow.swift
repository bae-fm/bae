import AppKit
import SwiftUI
import Testing

@testable import MacServices
@testable import bae
@testable import baeTestSupport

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
        // A view the window hosts apart from its own tree draws with what
        // the layer environment installs, as in the app's window.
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

/// The stores the app installs in its views' environment, read the way a
/// view reads them.
@MainActor
struct AppStores {
    public let importStore: ImportStore
    let uiStore: UiStore
    let importer: Importer
    let importList: ImportListSlot

    /// What `service` installs, read in one window inside `GridHost.alone`.
    static func read(from service: AppService) async throws -> AppStores {
        try await AppHostedView.read(
            in: service,
            what: "the probe to read the app's stores"
        ) { found in
            Probe(found: found)
        }
    }

    private struct Probe: View {
        let found: (AppStores) -> Void
        @Environment(ImportStore.self)
        private var importStore
        @Environment(UiStore.self)
        private var uiStore
        @Environment(Importer.self)
        private var importer
        @Environment(ImportListSlot.self)
        private var importList

        var body: some View {
            Color.clear.onAppear {
                found(
                    AppStores(
                        importStore: importStore,
                        uiStore: uiStore,
                        importer: importer,
                        importList: importList
                    )
                )
            }
        }
    }
}
