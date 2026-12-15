import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The card a selection of several folders is acted on through: what it lists,
/// what each row says it applies to, and where the card sits in the pane.
@MainActor
@Suite("The import bulk-selection pane")
struct MacImportBulkTests {
    private static let paneSize = NSSize(width: 900, height: 700)

    /// Where imported files go is a question only for a library with a cloud
    /// home, and it belongs to the import row: one pop-up in the card, before
    /// the row's count, which takes the clicks over it and adds no row.
    @Test("the destination pop-up is drawn only for a library that syncs")
    func theDestinationFollowsWhetherTheLibrarySyncs() async throws {
        // The fixture library has no cloud home: the app's own config.
        let own = try await GridHost.library().configStore
        try await Self.withHostedPane(configStore: own) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(Self.popUps(in: host).isEmpty)
        }

        // A library with a cloud home needs storage the fixture library
        // lacks and the core cannot add without writing it, so this config is
        // the preview's.
        try await Self.withHostedPane(
            configStore: PreviewData.connectedConfigStore(
                storage: PreviewData.previewStorage
            )
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let popUps = Self.popUps(in: host)
            #expect(popUps.count == 1)
            let popUp = try #require(popUps.first)
            #expect(
                try HostedMenus.opens(popUp),
                "a click on the pop-up reaches it, not the row around it"
            )
        }
        // The pop-up is a little taller than the count beside it, so the row
        // grows by that, never by a row of its own.
        let growth =
            Self.cardSize(showsStorageChoices: true).height
            - Self.cardSize(showsStorageChoices: false).height
        #expect(
            (0..<12).contains(growth),
            "the pop-up sits on the Import row and adds no row: \(growth)"
        )
    }

    // MARK: - Staging

    /// Two selected folders: one with a draft to import, one whose signals
    /// disagree.
    /// A row that applies to one of them is drawn beside rows that apply to
    /// both, which is what the card is for.
    private static let selectedKeys = [
        PreviewData.importTabCandidate.key,
        PreviewData.importTabDisagreementCandidate.key,
    ]

    /// What the two selected folders offer, as core would summarize it.
    private static func selection() -> ImportSelection {
        PreviewData.selectedImportTabPair()
    }

    private static func card(
        showsStorageChoices: Bool = false
    ) -> ImportCandidateBulkSelectionCard {
        card(
            offers: ImportCandidateActionOffer.selection(selection().summary),
            showsStorageChoices: showsStorageChoices
        )
    }

    private static func card(
        offers: [ImportCandidateActionOffer],
        showsStorageChoices: Bool = false
    ) -> ImportCandidateBulkSelectionCard {
        ImportCandidateBulkSelectionCard(
            selectedCount: selectedKeys.count,
            offers: offers,
            isRunning: false,
            showsStorageChoices: showsStorageChoices,
            importDestination: .constant(.cloud),
            onPerform: { _ in }
        )
    }

    /// The pane over the two selected folders, at a size far larger than the
    /// card — which is what its centering has to answer for.
    private static func withHostedPane<Value>(
        configStore: ConfigStore,
        _ body: (NSWindow, NSHostingView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await AppHostedWindow.with(
            AnyView(
                MacImportBulk(
                    importDestination: .constant(.cloud),
                    onPerform: { _ in }
                )
                .environment(selection())
                .environment(configStore)
                .background(Theme.background)
                .frame(width: paneSize.width, height: paneSize.height)
            ),
            in: .mainWindow,
            size: paneSize
        ) {
            try await body($0, $1)
        }
    }

    private static func cardSize(showsStorageChoices: Bool) -> NSSize {
        NSHostingView(
            rootView: card(showsStorageChoices: showsStorageChoices)
                .environment(BugReports.recording())
        )
        .fittingSize
    }

    /// The destination choice is the pop-up the hosted tree holds.
    private static func popUps(in host: NSView) -> [NSView] {
        HostedMenus.controls(in: host)
    }
}
