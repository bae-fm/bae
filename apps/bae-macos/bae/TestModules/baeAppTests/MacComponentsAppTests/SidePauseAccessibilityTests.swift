import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The side pause card as a screen reader meets it.
@MainActor
@Suite("Side pause card")
struct SidePauseAccessibilityTests {
    @Test("the card is named by its title, with its controls inside it")
    func cardIsNamedByItsTitle() async throws {
        let prompt = BridgeSidePausePrompt(
            id: "side-pause",
            ended: .sided(sideLetter: "A"),
            countdown: nil
        )
        let tree = try await SnapshotTestSupport.withHostedWindow(
            MacSidePause(
                prompt: prompt,
                keepPausing: .constant(true),
                onAnswer: { _ in }
            ),
            size: CGSize(width: 874, height: 340)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try AccessibilityTree.read(
                of: window,
                subject: "side pause card"
            )
        }

        let card = try #require(
            tree.nodes.firstIndex {
                $0.role == NSAccessibility.Role.group.rawValue
                    && $0.names.contains(prompt.title())
            },
            "\(tree.nodes.map { "\($0.role) \($0.names)" })"
        )
        // A node's parent comes before it, so one pass finds what the card
        // holds at any depth.
        var inside: Set<Int> = [card]
        for (index, node) in tree.nodes.enumerated() {
            if let parent = node.parent, inside.contains(parent) {
                inside.insert(index)
            }
        }
        let names = inside.flatMap { tree.nodes[$0].names }
        #expect(names.contains(prompt.keepPausingLabel()))
        #expect(names.contains("Close"))
        #expect(names.contains("Play"))
    }
}
