import AppKit
import BaeKit
import Foundation
import SwiftUI
import Testing

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

@MainActor
struct ImportOnlineBrowserTests {
    /// A candidate's detail that core sends again, as it does when
    /// identification lands, leaves the pane where it was.
    @Test
    func automaticIdentificationKeepsTheOpenResultsVisible() async throws {
        try await ImportListHosting.withApp { app in
            // A row with a draft, which a typed title changes. The list is
            // not narrowed: a title the filter does not match would drop the
            // row, and the selection with it.
            let (position, row) = try #require(
                ImportListHosting.firstDraftRow(in: app.slot),
                "a row with a draft among the first rows"
            )
            let key = row.candidateKey
            app.slot.selection.select([key])
            let store = app.stores.importStore
            var moves: [PaneMove] = []
            let view = StoredCandidateBrowser(key: key, importStore: store) {
                moves.append($1)
            }
            try await app.hosting(
                view,
                size: NSSize(width: 800, height: 500)
            ) { window, host in
                try await SnapshotTestSupport.settle(host)
                let detail = try #require(store.candidate(forKey: key))
                try app.changeTitle(of: row, at: position, to: "New title")
                try await app.settled(in: window)

                #expect(store.candidate(forKey: key) != detail)
                #expect(moves.isEmpty)
            }
        }
    }
}

/// The browser of the candidate the store shows for `key`, as the import
/// window's pane builds it.
private struct StoredCandidateBrowser: View {
    let key: Data
    let importStore: ImportStore
    let onMovePane: (Data, PaneMove) -> Void
    @State
    private var identifyFollower = CandidateIdentifyFollower()

    var body: some View {
        if let candidate = importStore.candidateShown(whileSelecting: key) {
            ImportOnlineMetadataBrowser(
                candidate: candidate,
                importStore: importStore,
                identifyFollower: identifyFollower,
                endEditing: { _ in Task { .stored } },
                onMovePane: onMovePane
            )
            .equatable()
        }
    }
}
