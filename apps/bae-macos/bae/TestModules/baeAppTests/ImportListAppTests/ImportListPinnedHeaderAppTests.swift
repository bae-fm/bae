import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The header of the group on top, pinned over the import list's rows.
@MainActor
@Suite("The import list's pinned header")
struct ImportListPinnedHeaderAppTests {
    @Test(
        "a press on the header pinned over its own row folds its group"
    )
    func aPressOnTheHeaderPinnedOverItsRowFoldsItsGroup() async throws {
        try await ImportListFixture.open(answers: Self.fixture) { run in
            let table = try ImportListFixture.table(in: run)
            let strip = try Self.strip(of: table)
            let resting = try run.control(Self.name)
            let initial = try #require(
                run.handle.fakeImport.list.countRequests.all.last
            )
            try await Self.scroll(table, to: 4, in: run)
            let point = run.frame(of: resting).center
            let content = try #require(run.window.contentView)
            let pressed = try #require(content.hitTest(run.inWindow(point)))
            #expect(pressed.isDescendant(of: strip))

            let before = run.calls("importList.viewChange").count
            let over = try await run.overBudget(
                .importList(.fold(.collapseGroup)),
                settling: "the group to fold",
                until: { run.calls("importList.viewChange").count > before }
            ) {
                try run.click(at: point)
            }

            #expect(try !run.lists("Release 01"))
            run.expectViewChange(
                initial,
                ImportListFixture.request(
                    order: initial.view.order,
                    folds: .only(groups: [Self.key])
                ),
                after: before
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "a screen reader hears one header for a group, while its row shows and after it has left view"
    )
    func aScreenReaderHearsEachHeaderOnce() async throws {
        try await ImportListFixture.open(answers: Self.fixture) { run in
            let table = try ImportListFixture.table(in: run)
            let strip = try Self.strip(of: table)
            #expect(try Self.headers(in: run) == 1)

            try await Self.scroll(table, to: 4, in: run)
            #expect(!strip.isHidden)
            #expect(try Self.headers(in: run) == 1)

            let third = table.rect(ofRow: 3).minY
            try await Self.scroll(table, to: third, in: run)
            #expect(!table.visibleRect.intersects(table.rect(ofRow: 0)))
            #expect(!strip.isHidden)
            #expect(try Self.headers(in: run) == 1)
        }
    }

    /// The buttons the accessibility tree names for the group.
    private static func headers(in run: HarnessWindow) throws -> Int {
        try run.elements(of: .button)
            .filter { $0.names.contains(name) }
            .count
    }

    private static func strip(of table: NSTableView) throws
        -> ImportListPinnedHeaderStrip
    {
        try #require(table.delegate as? ImportCandidateTableCoordinator)
            .pinnedStrip
    }

    /// Scroll the table's top edge to `offset`, as the person's scroll does.
    private static func scroll(
        _ table: NSTableView,
        to offset: CGFloat,
        in run: HarnessWindow
    ) async throws {
        let scrollView = try #require(table.enclosingScrollView)
        scrollView.contentView.scroll(to: NSPoint(x: 0, y: offset))
        scrollView.reflectScrolledClipView(scrollView.contentView)
        try await run.settled()
    }

    private static let key = BridgeFolderReleaseDecisionKey(
        watchedFolderPath: Data("/imports".utf8),
        relativeFolder: Data("Folder group".utf8)
    )
    private static let name = "Folder group"

    /// One group of more releases than the window shows, open or folded as
    /// the request's folds say.
    private static let fixture: FakeImportList.Fixture = {
        let open = header(expanded: true)
        let members = (1...40)
            .map { index in
                ImportListFixture.item(
                    String(format: "Release %02d", index),
                    group: .init(header: open, last: index == 40)
                )
            }
        let expanded =
            [BridgeImportListItem.groupHeader(header: open)]
            + members
        let folded = [
            BridgeImportListItem.groupHeader(header: header(expanded: false))
        ]
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: true),
            entries: [.init(filter: .all, count: 40, selectable: true)],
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
                        tabs: .init(pending: 40, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in
                .init(opening: .inPlace(position: nil), left: [])
            }
        )
    }()

    private static func header(expanded: Bool) -> BridgeImportGroupHeader {
        PreviewData.groupHeader(
            key: key,
            name: name,
            expanded: expanded,
            entryCount: 40,
            showsNoMember: !expanded
        )
    }
}
