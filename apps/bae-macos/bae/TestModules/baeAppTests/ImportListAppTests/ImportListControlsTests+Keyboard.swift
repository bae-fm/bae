import AppKit
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ImportListControlsTests {
    /// The button's picture is its sign of the keyboard: a button that opens
    /// bae's menu reports no focus to the accessibility tree.
    @Test("Tab reaches the list menu's button, and Space opens it")
    func tabReachesTheListMenuButtonAndSpaceOpensIt() async throws {
        try await ImportListFixture.open { run in
            try await SnapshotTestSupport.withKeyboardNavigation(in: run.window)
            {
                try await run.withKeyFocus {
                    let resting = try Self.drawnListMenuButton(in: run)
                    try run.press("Filter", as: .textField)
                    try await run.settled("the filter to take the keyboard")

                    try run.key(.tab)
                    try await run.settled("Tab to move the keyboard")
                    let ringed = try Self.drawnListMenuButton(in: run)
                    #expect(ringed != resting)

                    let over = try await run.overBudget(
                        .importList(.openMenu),
                        settling: "the import menu to open",
                        until: { OpenMenu.lines() != nil }
                    ) {
                        try run.key(.space)
                    }
                    #expect(OpenMenu.line("Newest first") != nil)

                    try run.key(.escape)
                    try await run.settled("the import menu to close") {
                        OpenMenu.lines() == nil
                    }
                    // SwiftUI draws a button that Space pressed as pressed
                    // for a moment after.
                    try await Wait.untilIdle(
                        before: ContinuousClock.now.advanced(by: .seconds(5)),
                        file: #filePath,
                        line: #line
                    ) {
                        try Self.drawnListMenuButton(in: run) == ringed
                    }
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        }
    }

    /// The list menu's button as the window draws it, with the room of its
    /// focus ring around it.
    private static func drawnListMenuButton(in run: HarnessWindow) throws
        -> Data
    {
        let frame = run.frame(of: try run.importMenu())
        let content = try #require(run.window.contentView)
        let centre = content.convert(
            run.inWindow(CGPoint(x: frame.midX, y: frame.midY)),
            from: nil
        )
        let ringed = frame.insetBy(dx: -3, dy: -3).size
        let bitmap = try SnapshotTestSupport.bitmap(
            of: content,
            in: NSRect(
                x: centre.x - ringed.width / 2,
                y: centre.y - ringed.height / 2,
                width: ringed.width,
                height: ringed.height
            )
        )
        return try #require(bitmap.tiffRepresentation)
    }
}
