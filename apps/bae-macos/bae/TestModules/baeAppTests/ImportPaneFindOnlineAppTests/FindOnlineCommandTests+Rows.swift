import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension FindOnlineCommandTests {
    /// Core refuses each pick, so that Find online stays up for the next.
    @Test("Tab reaches the rows in order and VoiceOver reads their cells")
    func rowsAreReadAndPickedInOrder() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.answerPicks(on: fake, refusing: ["rel-123", "rel-456"])
        } _: { run in
            try await run.withKeyFocus {
                var group = PreviewData.searchGroupExactBridge
                group.sections[0].pressings[1].inLibrary = true
                try await Self.showMatches(in: run, group: group)
                let words =
                    try AccessibilityTree.read(
                        of: run.window,
                        subject: "the pane"
                    )
                    .nodes.compactMap { $0.textWords ?? Self.dotName($0) }
                #expect(
                    words.drop { $0 != "1988" }.prefix(Self.rowWords.count)
                        == Self.rowWords[...],
                    "\(words)"
                )
                let picks = PreviewData.exactPressings.map {
                    "\(ImportPaneFixture.encodedKey), \($0.pick)"
                }

                try await SnapshotTestSupport.withKeyboardNavigation(
                    in: run.window
                ) {
                    try await Self.tabToAPressing(in: run)
                    #expect(
                        try Self.focusedPressing(in: run) == Self.firstPressing
                    )
                    try HostedInput.keyDown(.tab, in: run.window)
                    try await run.settled()
                    #expect(
                        try Self.focusedPressing(in: run) == Self.secondPressing
                    )
                    try await Self.expectRefusedPick(number: 1, in: run) {
                        try HostedInput.keyDown(.space, in: run.window)
                    }
                }
                #expect(run.calls(Self.selectCall) == [picks[1]])

                let cell = try AccessibilityTree.element(
                    of: run.window,
                    role: kAXStaticTextRole,
                    saying: Self.firstPressing,
                    subject: "the pane"
                )
                try await Self.expectRefusedPick(number: 2, in: run) {
                    #expect(
                        AXUIElementPerformAction(
                            cell,
                            kAXPressAction as CFString
                        )
                            == .success
                    )
                }
                #expect(run.calls(Self.selectCall).last == picks[0])
            }
        }
    }

    // MARK: - The keyboard and VoiceOver

    /// The catalog number of the pressing whose row's control has the
    /// keyboard, where one of the two has it.
    static func focusedPressing(in run: HarnessWindow) throws -> String? {
        guard let view = run.window.firstResponder as? NSView else {
            return nil
        }
        let focused = view.convert(view.bounds, to: nil)
        let under = try [firstPressing, secondPressing]
            .filter { number in
                let text = try run.textFrame(number)
                return focused.contains(
                    CGPoint(
                        x: text.midX,
                        y: run.window.frame.height - text.midY
                    )
                )
            }
        // A view around the whole table has both rows under it.
        return under.count == 1 ? under.first : nil
    }

    /// Presses Tab until a pressing's row takes the keyboard.
    static func tabToAPressing(in run: HarnessWindow) async throws {
        // More than the window's stops before the rows.
        for _ in 0..<20 {
            try HostedInput.keyDown(.tab, in: run.window)
            try await run.settled()
            if try focusedPressing(in: run) != nil { return }
        }
        Issue.record("Tab reached no pressing's row")
    }

    /// Runs `pick`, which sends the `number`th pick, and waits for core's
    /// refusal of it to show.
    static func expectRefusedPick(
        number: Int,
        in run: HarnessWindow,
        _ pick: @MainActor () throws -> Void
    ) async throws {
        let over = try await run.overBudget(
            .importPane(.refusePickPressing),
            settling: "the row to say the pick failed",
            until: {
                try run.calls(selectCall).count == number
                    && run.element(named: "Retry", as: .button) != nil
            },
            pick
        )
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// The name of the dot in an identifier's column, which the tree lists as
    /// an image.
    static func dotName(_ node: AccessibilityTree.Node) -> String? {
        guard node.role == kAXImageRole else { return nil }
        return node.names.first
    }

    /// What VoiceOver reads of the two pressings' rows, in order. It skips an
    /// empty cell.
    static let rowWords = [
        "1988", "Label Name", firstPressing, "US", "CD", "Disc ID",
        "1996", "Label Name", secondPressing, "US", "CD", "In library",
        "Barcode",
    ]
}
