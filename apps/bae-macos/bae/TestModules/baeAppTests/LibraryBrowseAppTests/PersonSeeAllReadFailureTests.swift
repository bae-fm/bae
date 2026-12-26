import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@Suite("A person's See all that reads no rows")
struct PersonSeeAllReadFailureTests {
    private struct ReadFailed: Error {}

    @MainActor
    @Test("a failed read of the rows offers Retry")
    func reportsAFailedRead() async throws {
        let answers = UnansweredCount()
        let asked = Recorded(false)
        let reads = PersonReads(
            works: { _ in
                asked.change { $0 = true }
                return .failing(ReadFailed(), answers: answers)
            }
        )
        try await SnapshotTestSupport.withHostedWindow(
            Self.seeAll(reads: reads),
            size: Self.size
        ) { window, host in
            // The rows' read starts from a task of the view's own.
            try await Wait.until { asked.value }
            try await SnapshotTestSupport.settle(host, answering: answers)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "See all"
            )
            #expect(tree.nodes.contains { $0.names.contains("Retry") })
        }
    }

    @MainActor
    @Test(
        "Details beside a whole list that failed to read shows the causes",
        AppHost.foreground
    )
    func detailsShowWhyAWholeListFailed() async throws {
        let handle = PeopleWindow.handle()
        handle.fakePeople.personSectionError.change {
            $0 = BridgeError.Diagnostic(
                category: .databaseBusy,
                detail: "the read failed"
            )
        }
        let reads = PersonReads(
            handle: handle,
            unanswered: handle.line.unanswered,
            bugReporter: BugReports(RecordingBugReporter())
        )
        try await HostedComponent.hosting(
            Self.seeAll(reads: reads),
            size: Self.size,
            answers: handle.line
        ) { component in
            try await component.settle("the failed read to show") {
                try component.elements()
                    .contains { $0.names.contains("Details") }
            }

            try await component.interact(
                .personPage(.showSeeAllFailureDetails)
            ) {
                try component.click("Details")
            }

            let words = try component.words()
            #expect(
                words.contains { $0.contains("the read failed") },
                "\(words)"
            )
        }
    }

    private static let size = NSSize(width: 620, height: 720)

    /// A composer's works open to the whole list, over `reads`.
    @MainActor
    private static func seeAll(reads: PersonReads) -> some View {
        MacPersonSeeAll(
            seeAll: PersonSeeAll(
                personId: FakePeopleState.personId("Composer 01"),
                section: .works
            ),
            headReader: PersonHeadReader(),
            list: nil,
            columns: nil
        )
        .environment(BugReports.recording())
        .environment(Library(personReads: reads))
        .environment(UiStore())
        .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil }))
    }
}
