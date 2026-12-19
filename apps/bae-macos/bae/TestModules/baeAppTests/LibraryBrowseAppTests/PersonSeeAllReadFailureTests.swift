import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing
import os

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@Suite("A person's See all that reads no rows")
struct PersonSeeAllReadFailureTests {
    private struct ReadFailed: Error {}

    @MainActor
    @Test("a failed read of the rows offers Retry")
    func reportsAFailedRead() async throws {
        let answers = UnansweredCount()
        let asked = OSAllocatedUnfairLock(initialState: false)
        let reads = PersonReads(
            works: { _ in
                asked.withLock { $0 = true }
                return .failing(ReadFailed(), answers: answers)
            }
        )
        try await SnapshotTestSupport.withHostedWindow(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(
                    personId: "composer-0",
                    personName: "Composer Name",
                    section: .works
                ),
                list: nil,
                columns: nil
            )
            .environment(BugReports.recording())
            .environment(Library(personReads: reads))
            .environment(UiStore())
            .environment(
                ImageStore(fetchLibraryImageBytes: { _, _ in nil })
            ),
            size: NSSize(width: 620, height: 720)
        ) { window, host in
            // The rows' read starts from a task of the view's own.
            try await Wait.until { asked.withLock { $0 } }
            try await SnapshotTestSupport.settle(host, answering: answers)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "See all"
            )
            #expect(tree.nodes.contains { $0.names.contains("Retry") })
        }
    }
}
