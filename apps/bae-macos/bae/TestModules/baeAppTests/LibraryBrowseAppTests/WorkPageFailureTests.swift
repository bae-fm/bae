import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import ShotsHarness
@testable import baeTestSupport

/// A work's page one of whose reads failed before the page had anything to
/// show: the page says so in place of the work, and offers to read again.
@MainActor
@Suite("A work's page whose read failed")
struct WorkPageFailureTests {
    private static let size = NSSize(width: 700, height: 500)

    @Test("the page offers Details and Retry, and Retry reads again")
    func failedReadIsShownAndRetried() async throws {
        let heads = Counter()
        let reads = WorkPageReads(
            head: { Self.head(failing: heads.increment() == 1) },
            parts: { Self.answering([]) },
            releases: { Self.answering([]) },
            tracks: { Self.answering([]) },
            sections: {
                Self.answering(
                    BridgeWorkSections(
                        childWorkCount: 0,
                        releaseCount: 0,
                        trackCount: 0
                    )
                )
            }
        )
        try await SnapshotTestSupport.withHostedWindow(
            MacLibraryWork(workId: "work-1")
                .environment(
                    LibraryProjectionStore(
                        library: Library(workPageReads: reads)
                    )
                )
                .environment(UiStore()),
            size: Self.size
        ) { window, host in
            try await Wait.untilLaidOut(host) {
                try Self.buttons(in: window).contains("Retry")
            }
            #expect(try Self.buttons(in: window) == ["Details", "Retry"])

            let retry = try #require(
                try AccessibilityTree.elements(
                    of: window,
                    roles: [kAXButtonRole],
                    subject: Self.subject
                )
                .last
            )
            #expect(
                AXUIElementPerformAction(retry, kAXPressAction as CFString)
                    == .success
            )
            try await Wait.untilLaidOut(host) {
                try Self.buttons(in: window).isEmpty
            }
            #expect(heads.count == 2)
        }
    }

    private static let subject = "the work's page"

    private static func buttons(in window: NSWindow) throws -> [String?] {
        try AccessibilityTree.read(of: window, subject: subject)
            .nodes
            .filter { $0.role == kAXButtonRole }
            .map(\.controlName)
    }

    /// A read of the work itself: one that fails once and then waits, or one
    /// that answers that the library has no such work.
    private nonisolated static func head(
        failing: Bool
    ) -> DetailQuery<BridgeWorkSummary> {
        guard failing else {
            return KeyedDetailQuery(
                setId: { _ in },
                values: .fixed(DetailDelivery(id: "work-1", value: nil))
            )
        }
        let asks = Counter()
        return KeyedDetailQuery(
            setId: { _ in },
            values: PulledValues(read: {
                if asks.increment() == 1 {
                    throw BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: "the work read failed"
                    )
                }
                try await Task.sleep(for: .seconds(3600))
                throw CancellationError()
            })
        )
    }

    private nonisolated static func answering<Value: Sendable>(
        _ value: Value
    ) -> DetailQuery<Value> {
        KeyedDetailQuery(
            setId: { _ in },
            values: .fixed(DetailDelivery(id: "work-1", value: value))
        )
    }
}
