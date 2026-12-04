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
            // The third fixture folder, linked to a release, so a typed title changes its row.
            app.slot.setFilterText("Release 002")
            try await Wait.until("the list to narrow to the folder") {
                app.slot.current?.request.view.filterText == "Release 002"
                    && app.slot.list?.row(at: 0) != nil
            }
            let key = try #require(
                ImportListHosting.candidateKey(app.slot.list?.row(at: 0))
            )
            let before = try #require(app.slot.list?.row(at: 0))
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
                    app.slot.list?.row(at: 0).map { $0 != before } ?? false
                }
                try await SnapshotTestSupport.settle(host)

                #expect(moves.isEmpty)
            }
        }
    }
}
