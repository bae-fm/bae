import AppKit
import BaeKit
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import list's Found filter")
struct ImportFoundFilterTests {
    @Test("Found shows the filter counts and disables empty entries")
    func menuShowsFoundCounts() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                let menu = try run.importMenu()
                let over = try await run.overBudget(
                    .importList(.openMenu),
                    settling: "the import menu to open",
                    until: { OpenMenu.lines() != nil }
                ) {
                    try run.openImportMenu(menu)
                }

                for title in ["All (3)", "Needs you (1)", "Not looked up (2)"] {
                    #expect(
                        OpenMenu.line(title)?.isAccessibilityEnabled() == true
                    )
                }
                for title in [
                    "In progress (0)", "Identified (0)", "Unmatched (0)",
                ] {
                    #expect(
                        OpenMenu.line(title)?.isAccessibilityEnabled() == false
                    )
                }
                #expect(run.calls("importList.subscribeFilterEntries") == [""])
                #expect(run.calls("importList.viewChange").isEmpty)
                try run.key(.escape)
                try await run.settled("the import menu to close") {
                    OpenMenu.lines() == nil
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Choosing Needs you narrows Found and keeps its tab count")
    func filterNarrowsFoundRows() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                try await run.openImportMenu(showing: "Needs you (1)")

                let order = try run.checkedImportOrder()
                let original = ImportListFixture.request(.all, order: order)
                let over = try await run.overBudget(
                    .importList(.chooseFoundFilter),
                    settling: "the Needs you filter to apply",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try OpenMenu.press("Needs you (1)")
                }

                #expect(try run.lists("Release 01"))
                #expect(try !run.lists("Release 02"))
                #expect(try !run.lists("Release 03"))
                #expect(try run.lists("1 of 3"))
                #expect(try run.element(named: "Found, 3", as: .tab) != nil)

                let filtered = ImportListFixture.request(
                    .needsYou,
                    order: order
                )
                #expect(
                    run.calls("importList.subscribeListCount") == [
                        "\(original)", "\(filtered)",
                    ]
                )
                #expect(
                    run.calls("importList.subscribeListView").last?
                        .hasPrefix("\(filtered), ") == true
                )
                #expect(
                    run.calls("importList.viewChange") == [
                        "\(original), \(filtered), []"
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
