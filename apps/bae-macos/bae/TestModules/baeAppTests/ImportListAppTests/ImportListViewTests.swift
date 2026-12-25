import AppKit
import BaeKit
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import list's views")
struct ImportListViewTests {
    @Test("Opening Import shows Found and its rows")
    func opensImport() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: ImportListFixture.handle(),
            minimumCardRows: 0
        ) { run in
            try await run.withKeyFocus {
                let requests = run.calls("importList.subscribeListCount")
                #expect(requests.count == 1)
                let importTab = try run.control("Import", as: .tab)
                let over = try await run.overBudget(
                    .importList(.open),
                    settling: "the Import section to open",
                    until: { true }
                ) {
                    try run.click(centerOf: importTab)
                }
                #expect(try run.lists("Release 01"))
                #expect(try run.lists("Release 02"))
                #expect(try run.lists("Release 03"))
                #expect(try run.element(named: "Found, 3", as: .tab) != nil)
                #expect(run.calls("importList.subscribeListCount") == requests)
                #expect(run.calls("importList.viewChange").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Imported shows an empty list and keeps the tab counts")
    func showsImported() async throws {
        try await showsEmptyTab(
            "Imported, 0",
            tab: .done,
            interaction: .showImported
        )
    }

    @Test("Skipped shows an empty list and keeps the tab counts")
    func showsSkipped() async throws {
        try await showsEmptyTab(
            "Skipped, 0",
            tab: .skipped,
            interaction: .showSkipped
        )
    }

    @Test("Returning to Found restores the candidate rows")
    func showsFoundAgain() async throws {
        try await ImportListFixture.open { run in
            try run.press("Skipped, 0", as: .tab)
            try await run.settled("Skipped to show") {
                run.handle.fakeImport.list.countRequests.all.last?.view.tab
                    == .skipped
            }
            try #require(try run.lists("Nothing here yet"))
            let before = try #require(
                run.handle.fakeImport.list.countRequests.all.last
            )
            let found = ImportListFixture.request(order: before.view.order)
            let over = try await run.overBudget(
                .importList(.showFound),
                settling: "Found to restore the candidate rows",
                until: {
                    run.handle.fakeImport.list.countRequests.all.last == found
                }
            ) {
                try run.press("Found, 3", as: .tab)
            }
            for title in ["Release 01", "Release 02", "Release 03"] {
                #expect(try run.lists(title))
            }
            #expect(try !run.lists("Nothing here yet"))
            #expect(try run.element(named: "Found, 3", as: .tab) != nil)
            run.expectImportReads(found)
            #expect(
                run.calls("importList.viewChange").last
                    == "\(before), \(found), []"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The folder order changes the order of visible rows")
    func changesOrder() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                let menu = try run.importMenu()
                try run.openImportMenu(menu)
                try await run.settled("the import menu to open") {
                    OpenMenu.lines() != nil
                }
                let order = try run.checkedImportOrder()
                let next = BridgeImportListOrder.pathDescending
                let over = try await run.overBudget(
                    .importList(.changeOrder),
                    settling: "the folder order to change",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try OpenMenu.press("Folder name (Z–A)")
                }

                let rows = try run.texts()
                let first = try #require(rows.first { $0.text == "Release 01" })
                let last = try #require(rows.first { $0.text == "Release 03" })
                #expect(last.frame.minY < first.frame.minY)
                #expect(try run.element(named: "Found, 3", as: .tab) != nil)
                let request = ImportListFixture.request(order: next)
                let previous = ImportListFixture.request(order: order)
                let top = ImportListFixture.key(for: "Release 01")
                    .base64EncodedString()
                run.expectImportReads(request)
                #expect(
                    run.calls("importList.viewChange") == [
                        "\(previous), \(request), []"
                    ]
                )
                #expect(
                    run.calls("importList.candidatePosition")
                        .contains(
                            "\(request), \(top)"
                        )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Typing in the filter narrows Found by text")
    func filtersByText() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                let order = try run.importRequest().view.order
                let field = try run.middle(of: "Filter", as: .textField)
                try run.click(at: field)
                try await run.settled()
                let over = try await run.overBudget(
                    .importList(.search),
                    settling: "the text filter to apply",
                    until: { true }
                ) {
                    try run.type("2")
                }
                #expect(try !run.lists("Release 01"))
                #expect(try run.lists("Release 02"))
                #expect(try !run.lists("Release 03"))
                #expect(try run.lists("1 of 3"))
                run.expectImportReads(
                    ImportListFixture.request(text: "2", order: order)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    private func showsEmptyTab(
        _ name: String,
        tab: BridgeTriageTab,
        interaction: ImportListInteraction
    ) async throws {
        try await ImportListFixture.open { run in
            // The budget states the active app's work: in the inactive app
            // the window lays out once more.
            try await run.withKeyFocus {
                let order = try run.importRequest().view.order
                let over = try await run.overBudget(
                    .importList(interaction),
                    settling: "\(name) to open",
                    until: { true }
                ) {
                    try run.press(name, as: .tab)
                }
                #expect(try run.lists("Nothing here yet"))
                #expect(try run.element(named: "Found, 3", as: .tab) != nil)
                #expect(try !run.lists("Release 01"))
                run.expectImportReads(
                    ImportListFixture.request(tab: tab, order: order)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
