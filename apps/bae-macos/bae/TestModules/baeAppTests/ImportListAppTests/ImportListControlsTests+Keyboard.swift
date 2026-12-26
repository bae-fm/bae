import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ImportListControlsTests {
    @Test("Tab reaches the list menu's button, and Space opens it")
    func tabReachesTheListMenuButtonAndSpaceOpensIt() async throws {
        try await ImportListFixture.open { run in
            try await SnapshotTestSupport.withKeyboardNavigation(in: run.window)
            {
                try await run.withKeyFocus {
                    try run.press("Filter", as: .textField)
                    try await run.settled("the filter to take the keyboard")

                    try run.key(.tab)
                    try await run.settled("Tab to move the keyboard")
                    try Self.expectListMenuButtonFocused(in: run)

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
                    try Self.expectListMenuButtonFocused(in: run)
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        }
    }

    /// AppKit says that each of the table's cells has the focus too, whatever
    /// takes the keys.
    private static func expectListMenuButtonFocused(
        in run: HarnessWindow
    ) throws {
        let focused = try AccessibilityTree.focusedControls(
            in: run.window,
            subject: "the import list"
        )
        #expect(
            focused.contains(
                "\(kAXPopUpButtonRole) Sorting, filtering and watched folders"
            ),
            "\(focused)"
        )
    }
}
