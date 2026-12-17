import ApplicationServices
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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

    private enum Fold {
        case collapseGroup
        case expandGroup
        case collapseAllGroups
        case expandAllGroups

        var interaction: ImportListInteraction {
            switch self {
            case .collapseGroup: .collapseGroup
            case .expandGroup: .expandGroup
            case .collapseAllGroups: .collapseAllGroups
            case .expandAllGroups: .expandAllGroups
            }
        }

        var menuCommand: String? {
            switch self {
            case .collapseAllGroups: "Collapse all"
            case .expandAllGroups: "Expand all"
            case .collapseGroup, .expandGroup: nil
            }
        }

        @MainActor
        var result: BridgeImportListFolds {
            switch self {
            case .collapseGroup: .only(groups: [ImportListGroupTests.key])
            case .collapseAllGroups: .allBut(groups: [])
            case .expandGroup: .allBut(groups: [ImportListGroupTests.key])
            case .expandAllGroups: .only(groups: [])
            }
        }

        var opensMembers: Bool {
            self == .expandGroup || self == .expandAllGroups
        }
    }

    private func changeFold(_ fold: Fold) async throws {
        try await ImportListFixture.open(answers: Self.fixture) { run in
            let counts = run.handle.fakeImport.list.countRequests
            let initial = try #require(counts.all.last)
            let from = try await startingFolds(for: fold, in: run)
            let command = fold.menuCommand
            let header = try command == nil ? Self.headerButton(in: run) : nil
            if let command { try await showMenuCommand(command, in: run) }
            let before = run.calls("importList.viewChange").count
            let over = try await run.overBudget(
                .importList(fold.interaction),
                settling: "the group change to settle",
                until: { OpenMenu.lines() == nil }
            ) {
                if let command {
                    try OpenMenu.press(command)
                }
                else {
                    try Self.pressHeader(try #require(header))
                }
            }

            #expect(try run.element(named: Self.group.name, as: .button) != nil)
            #expect(try run.lists("Release 01"))
            #expect(try run.lists("Release 02") == fold.opensMembers)
            #expect(try run.lists("Release 03") == fold.opensMembers)
            #expect(try run.element(named: "Found, 3", as: .tab) != nil)
            let order = initial.view.order
            let original = ImportListFixture.request(order: order, folds: from)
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
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func showMenuCommand(_ title: String, in run: GridWindow)
        async throws
    {
        let menu = try run.importMenu()
        try #require(menu.accessibilityPerformPress())
        try await run.settled("the menu to show \(title)") {
            OpenMenu.line(title) != nil
        }
    }

    private func startingFolds(for fold: Fold, in run: GridWindow)
        async throws -> BridgeImportListFolds
    {
        switch fold {
        case .collapseGroup, .collapseAllGroups:
            return .only(groups: [])
        case .expandGroup, .expandAllGroups:
            try await showMenuCommand("Collapse all", in: run)
            try OpenMenu.press("Collapse all")
        }
        try await run.settled("the menu to close and the group to fold") {
            OpenMenu.lines() == nil
                && run.handle.fakeImport.list.countRequests.all.last?.folds
                    == .allBut(groups: [])
        }
        return .allBut(groups: [])
    }

    private static func headerButton(in run: GridWindow) throws -> AXUIElement {
        let buttons = try AccessibilityTree.elements(
            of: run.window,
            roles: [kAXButtonRole],
            subject: "the import list"
        )
        return try #require(
            try buttons.first { button in
                try [kAXDescriptionAttribute, kAXTitleAttribute]
                    .contains {
                        try AccessibilityTree.Reader.string(button, $0)
                            == group.name
                    }
            }
        )
    }

    private static func pressHeader(_ header: AXUIElement) throws {
        try #require(
            AXUIElementPerformAction(header, kAXPressAction as CFString)
                == .success
        )
    }

    private static let key = BridgeFolderReleaseDecisionKey(
        watchedFolderPath: Data("/imports".utf8),
        relativeFolder: Data("Folder group".utf8)
    )
    private static let group = BridgeTriageGroup(
        key: key,
        name: "Folder group",
        combinable: false
    )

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
        .init(
            stableKey: "folder-group",
            group: group,
            watchedFolderPath: key.watchedFolderPath,
            expanded: expanded,
            entryCount: 2,
            showsNoMember: !expanded
        )
    }
}
