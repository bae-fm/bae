import AppKit
import BaeKit
import Foundation
import SwiftUI
import Testing

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct ImportOnlineBrowserTests {
    /// A candidate's detail that core sends again, as it does when
    /// identification lands, leaves the pane where it was. The fixture
    /// library has no identification running, so the second value is the one
    /// a typed title makes.
    @Test
    func automaticIdentificationKeepsTheOpenResultsVisible() async throws {
        try await ImportListHosting.withApp { app in
            // A row with a draft, which a typed title changes. The list is
            // not narrowed: a title the filter does not match would drop the
            // row, and the selection with it.
            let (_, row) = try #require(
                ImportListHosting.firstDraftRow(in: app.slot),
                "a row with a draft among the first rows"
            )
            let key = row.candidateKey
            app.slot.selection.select([key])
            let store = app.stores.importStore
            try await Wait.until("the candidate's detail to arrive") {
                store.candidate(forKey: key) != nil
            }
            let detail = store.candidate(forKey: key)
            var moves: [PaneMove] = []
            let view = ImportOnlineMetadataBrowser(
                candidateKey: key,
                endEditing: {},
                onMovePane: { moves.append($1) }
            )
            try await app.hosting(
                view,
                size: NSSize(width: 800, height: 500)
            ) { _, host in
                try await SnapshotTestSupport.settle(host)
                try await app.stores.importer.setCandidateEditField(
                    key,
                    .albumTitle,
                    "Typed \(UUID().uuidString)"
                )
                try await Wait.until("the new detail to reach the store") {
                    store.candidate(forKey: key) != detail
                }
                try await SnapshotTestSupport.settle(host)

                #expect(moves.isEmpty)
            }
        }
    }
}
