import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A disclosure in a grouped form, as Settings shows one.
@MainActor
@Suite("Disclosure")
struct MacDisclosureTests {
    @Test("a click opens and closes the rows, and closed rows are gone")
    func disclosureRemovesChildren() async throws {
        let size = NSSize(width: 400, height: 200)
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            Form {
                MacDisclosure {
                    Text(verbatim: "Child row")
                } label: {
                    Text(verbatim: "Advanced")
                }
            }
            .formStyle(.grouped)
            .frame(width: size.width, height: size.height)
            .environment(\.viewWorkCounter, counter),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            @MainActor
            func rows() throws -> [AccessibilityTree.Node] {
                try AccessibilityTree.read(of: window, subject: "disclosure")
                    .nodes
                    .filter {
                        if case .text("Child row") = $0.value { return true }
                        return $0.names.contains("Child row")
                    }
            }
            @MainActor
            func clickHeader() async throws {
                let header = try #require(
                    AccessibilityTree.read(of: window, subject: "disclosure")
                        .nodes
                        .first {
                            $0.role == NSAccessibility.Role.button.rawValue
                                && $0.names.contains("Advanced")
                        }
                )
                counter.startInteraction()
                try HostedInput.click(header, in: window)
                try await SnapshotTestSupport.settle(host)
            }
            #expect(try rows().isEmpty)
            // The chevron turns in its row as the rows come and go.
            let oneTurn = [
                "MacDisclosure": 1, "MacItem": 1, "DisclosureChevron": 1,
            ]

            try await clickHeader()
            #expect(try !rows().isEmpty)
            #expect(counter.bodyRuns == oneTurn)

            try await clickHeader()
            #expect(try rows().isEmpty)
            #expect(counter.bodyRuns == oneTurn)
        }
    }
}
