import AppKit
import BaeKit
import Foundation
import SwiftUI
import Testing

@testable import bae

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
            let (position, row) = try #require(
                ImportListHosting.firstDraftRow(in: app.slot),
                "a row with a draft among the first rows"
            )
            let key = row.candidateKey
            let before = try #require(app.slot.list?.row(at: position))
            app.slot.selection.select([key])
            let store = app.service.importStore
            try await Wait.until("the candidate's detail to arrive") {
                store.candidate(forKey: key) != nil
            }
            var moves: [PaneMove] = []
            let view = ImportOnlineMetadataBrowser(
                candidateKey: key,
                endEditing: {},
                onMovePane: { moves.append($0) }
            )
            try await app.hosting(
                view,
                size: NSSize(width: 800, height: 500)
            ) { _, host in
                try await SnapshotTestSupport.settle(host)
                try await app.service.importer.setCandidateEditField(
                    key,
                    .albumTitle,
                    "Typed \(UUID().uuidString)"
                )
                // The typed title reaches the list's row and the candidate's
                // detail from the same write: wait for the row.
                try await Wait.until("the typed title to reach the list") {
                    app.slot.list?.row(at: position).map { $0 != before }
                        ?? false
                }
                try await SnapshotTestSupport.settle(host)

                #expect(moves.isEmpty)
            }
        }
    }
}
