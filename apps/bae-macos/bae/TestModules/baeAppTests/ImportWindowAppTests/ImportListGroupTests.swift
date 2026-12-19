import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Folding folders in the import list")
struct ImportListGroupTests {
    @Test("Clicking an open group hides its members")
    func collapsesGroup() async throws {
        try await changeFold(.collapseGroup)
    }

    @Test("Clicking a folded group shows its members")
    func expandsGroup() async throws {
        try await changeFold(.expandGroup)
    }

    @Test("Collapse all hides members and keeps the headers")
    func collapsesAllGroups() async throws {
        try await changeFold(.collapseAllGroups)
    }

    @Test("Expand all shows the members under their headers")
    func expandsAllGroups() async throws {
        try await changeFold(.expandAllGroups)
    }

    private func changeFold(_ fold: ImportListFold) async throws {
        try await ImportListFixture.open(answers: Self.fixture) { run in
            let steps: @MainActor () async throws -> Void = {
                let counts = run.handle.fakeImport.list.countRequests
                let initial = try #require(counts.all.last)
                let from = try await startingFolds(for: fold, in: run)
                let perform: @MainActor () throws -> Void
                if let command = fold.menuCommand {
                    try await run.openImportMenu(showing: command)
                    perform = { try OpenMenu.press(command) }
                }
                else {
                    let point = try run.middle(of: Self.name)
                    perform = {
                        try HostedInput.click(
                            at: run.inWindow(point),
                            in: run.window
                        )
                    }
                }
                let before = run.calls("importList.viewChange").count
                let selection = run.handle.fakeImport.list.selectionWrites.all
                let over = try await run.overBudget(
                    .importList(.fold(fold)),
                    settling: "the group change to settle",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try perform()
                }

                #expect(try run.element(named: Self.name, as: .button) != nil)
                #expect(try run.lists("Release 01"))
                #expect(try run.lists("Release 02") == fold.opensMembers)
                #expect(try run.lists("Release 03") == fold.opensMembers)
                #expect(try run.element(named: "Found, 3", as: .tab) != nil)
                let order = initial.view.order
                let original = ImportListFixture.request(
                    order: order,
                    folds: from
                )
                let requested = ImportListFixture.request(
                    order: order,
                    folds: fold.result
                )
                run.expectImportReads(requested)
                #expect(
                    Array(run.calls("importList.viewChange").dropFirst(before))
                        == ["\(original), \(requested), []"]
                )
                #expect(run.calls("importList.candidatePosition").isEmpty)
                #expect(
                    run.handle.fakeImport.list.selectionWrites.all == selection
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            // Each fold but a click on an open group's header uses the import
            // menu, for its command or to fold the groups first, and a menu
            // takes the key focus while it is open. The click reaches the
            // header in the inactive app.
            if fold == .collapseGroup {
                try await steps()
            }
            else {
                try await run.withKeyFocus(steps)
            }
        }
    }

    private func startingFolds(for fold: ImportListFold, in run: HarnessWindow)
        async throws -> BridgeImportListFolds
    {
        switch fold {
        case .collapseGroup, .collapseAllGroups:
            return .only(groups: [])
        case .expandGroup, .expandAllGroups:
            try await run.openImportMenu(showing: "Collapse all")
            try OpenMenu.press("Collapse all")
        }
        try await run.settled("the menu to close and the group to fold") {
            OpenMenu.lines() == nil
                && run.handle.fakeImport.list.countRequests.all.last?.folds
                    == .allBut(groups: [])
        }
        return .allBut(groups: [])
    }

    fileprivate static let key = BridgeFolderReleaseDecisionKey(
        watchedFolderPath: Data("/imports".utf8),
        relativeFolder: Data("Folder group".utf8)
    )
    private static let name = "Folder group"

    private static let fixture: FakeImportList.Fixture = {
        let open = header(expanded: true)
        let closed = header(expanded: false)
        let outside = ImportListFixture.item("Release 01")
        let expanded: [BridgeImportListItem] = [
            .groupHeader(header: open),
            ImportListFixture.item(
                "Release 02",
                group: .init(header: open, last: false)
            ),
            ImportListFixture.item(
                "Release 03",
                group: .init(header: open, last: true)
            ),
            outside,
        ]
        let folded: [BridgeImportListItem] = [
            .groupHeader(header: closed), outside,
        ]
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: true),
            entries: [
                .init(filter: .all, count: 3, selectable: true),
                .init(filter: .notLookedUp, count: 3, selectable: true),
            ],
            list: { [key] request in
                let showsMembers: Bool =
                    switch request.folds {
                    case .only(let groups): !groups.contains(key)
                    case .allBut(let groups): groups.contains(key)
                    }
                let rows = showsMembers ? expanded : folded
                return .init(
                    rows: rows,
                    count: .init(
                        rows: UInt64(rows.count),
                        narrowed: nil,
                        tabs: .init(pending: 3, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .inPlace, left: []) }
        )
    }()

    private static func header(expanded: Bool) -> BridgeImportGroupHeader {
        PreviewData.groupHeader(
            key: key,
            name: name,
            expanded: expanded,
            entryCount: 2,
            showsNoMember: !expanded
        )
    }
}

extension ImportListFold {
    fileprivate var menuCommand: String? {
        switch self {
        case .collapseAllGroups: "Collapse all"
        case .expandAllGroups: "Expand all"
        case .collapseGroup, .expandGroup: nil
        }
    }

    @MainActor
    fileprivate var result: BridgeImportListFolds {
        switch self {
        case .collapseGroup: .only(groups: [ImportListGroupTests.key])
        case .collapseAllGroups: .allBut(groups: [])
        case .expandGroup: .allBut(groups: [ImportListGroupTests.key])
        case .expandAllGroups: .only(groups: [])
        }
    }

    fileprivate var opensMembers: Bool {
        self == .expandGroup || self == .expandAllGroups
    }
}
