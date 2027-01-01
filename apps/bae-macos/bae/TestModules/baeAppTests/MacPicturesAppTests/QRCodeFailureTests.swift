import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeTestSupport

/// Where no QR code can hold what a sheet or a page would show, it says so in
/// the code's place.
@MainActor
@Suite("QR code failure")
struct QRCodeFailureTests {
    /// Longer than the largest QR code holds.
    private static let tooLong = String(repeating: "a", count: 4_000)

    @Test("a scan code too long to draw says so and still offers Copy code")
    func scanCodeShowsTheNotice() async throws {
        let tree = try await Self.tree(
            of: MacScanCode(
                instruction: "Scan the QR code on their device.",
                qr: Self.tooLong,
                code: "PAIR-1234"
            )
        )
        #expect(
            tree.nodes.compactMap(\.textWords)
                .contains(
                    "bae could not draw the QR code. You can still copy the code."
                )
        )
        #expect(
            !tree.nodes.contains { $0.names.contains("QR code") }
        )
        #expect(tree.nodes.contains { $0.names.contains("Copy code") })
    }

    @Test("a printed restore code too long to draw says to type it")
    func restoreCodePageShowsTheLine() async throws {
        let tree = try await Self.tree(
            of: RestoreCodePage(
                code: Self.tooLong,
                location: .cloudKit(container: "", owner: "", zone: ""),
                date: Date(timeIntervalSince1970: 0)
            )
        )
        #expect(
            tree.nodes.compactMap(\.textWords)
                .contains(
                    "bae could not draw the QR code. You can still type the code."
                )
        )
    }

    private static func tree(
        of view: some View
    ) async throws -> AccessibilityTree {
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: RestoreCodePage.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try AccessibilityTree.read(
                of: window,
                subject: "QR code failure"
            )
        }
    }
}
