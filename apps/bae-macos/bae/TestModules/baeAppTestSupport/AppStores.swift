import BaeKit
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import baeTestSupport

/// The stores the app installs in its views' environment, read the way a
/// view reads them.
@MainActor
struct AppStores {
    public let importStore: ImportStore
    let uiStore: UiStore
    let importList: ImportListSlot

    /// Reads the test's environment after the fake has delivered its first answers.
    static func read(
        fake: OwedAnswers,
        installing: (AnyView) -> AnyView
    ) async throws -> AppStores {
        let found = Recorded<AppStores?>(nil)
        return try await SnapshotTestSupport.withHostedWindow(
            installing(
                AnyView(Probe { stores in found.change { $0 = stores } })
            ),
            size: NSSize(width: 10, height: 10),
            fake: fake
        ) { _, _ in
            try #require(found.value)
        }
    }

    private struct Probe: View {
        let found: (AppStores) -> Void
        @Environment(ImportStore.self)
        private var importStore
        @Environment(UiStore.self)
        private var uiStore
        @Environment(ImportListSlot.self)
        private var importList

        var body: some View {
            Color.clear.onAppear {
                found(
                    AppStores(
                        importStore: importStore,
                        uiStore: uiStore,
                        importList: importList
                    )
                )
            }
        }
    }
}
