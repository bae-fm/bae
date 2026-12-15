import BaeKit
import BaeKitStore
import SwiftUI

@testable import MacServices

/// The stores the app installs in its views' environment, read the way a
/// view reads them.
@MainActor
struct AppStores {
    public let importStore: ImportStore
    let uiStore: UiStore
    let importer: Importer
    let importList: ImportListSlot

    /// What the app installs, read in one window inside `GridHost.alone`.
    static func read() async throws -> AppStores {
        try await AppHostedWindow.read(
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
