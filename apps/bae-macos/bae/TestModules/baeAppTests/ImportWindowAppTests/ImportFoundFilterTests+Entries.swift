import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

extension ImportFoundFilterTests {
    @Test("All restores the four needs-you rows and the other Found rows")
    func showsAllFound() async throws {
        try await chooses(.all, interaction: .showAllFound)
    }

    @Test(
        "Needs you includes the unresolved lookup and the three kinds of failure"
    )
    func showsAllNeedsYouReasons() async throws {
        try await chooses(.needsYou, interaction: .showNeedsYouFound)
    }

    @Test("Identified shows the linked draft")
    func showsIdentifiedFound() async throws {
        try await chooses(.identified, interaction: .showIdentifiedFound)
    }

    @Test("Unmatched shows the row the lookup left without a match")
    func showsUnmatchedFound() async throws {
        try await chooses(.unmatched, interaction: .showUnmatchedFound)
    }

    @Test("Not looked up shows the row with no lookup")
    func showsNotLookedUpFound() async throws {
        try await chooses(.notLookedUp, interaction: .showNotLookedUpFound)
    }

    private func chooses(
        _ filter: BridgePendingFilter,
        interaction: ImportListInteraction
    ) async throws {
        try await ImportListFixture.open(answers: Self.entriesFixture) { run in
            try await run.withKeyFocus {
                let entry = try #require(
                    Self.entries.first { $0.filter == filter }
                )
                try await run.openImportMenu(showing: "All (7)")
                if filter == .all {
                    try OpenMenu.press("Needs you (4)")
                    try await run.settled("Needs you to apply") {
                        OpenMenu.lines() == nil
                    }
                    try await run.openImportMenu(showing: "All (7)")
                }
                for entry in Self.entries {
                    #expect(
                        OpenMenu.line(entry.menuTitle)?.isAccessibilityEnabled()
                            == !entry.titles.isEmpty
                    )
                }
                let order = try run.checkedImportOrder()
                let oldFilter: BridgePendingFilter =
                    filter == .all ? .needsYou : .all
                let old = ImportListFixture.request(oldFilter, order: order)
                let requested = ImportListFixture.request(filter, order: order)
                let item = try #require(OpenMenu.line(entry.menuTitle))
                let before = run.calls("importList.viewChange").count
                let over = try await run.overBudget(
                    .importList(interaction),
                    settling: "\(entry.name) to apply",
                    until: {
                        run.handle.fakeImport.list.countRequests.all.last
                            == requested
                    }
                ) {
                    try #require(item.accessibilityPerformPress())
                }
                reportBudget(over, in: run)
                #expect(OpenMenu.lines() == nil)
                let titles = Set(try run.texts().map(\.text))
                #expect(titles.intersection(Self.titles) == Set(entry.titles))
                #expect(try run.element(named: "Found, 7", as: .tab) != nil)
                if filter != .all {
                    #expect(titles.contains("\(entry.titles.count) of 7"))
                }
                run.expectImportReads(requested)
                #expect(
                    Array(run.calls("importList.viewChange").dropFirst(before))
                        == ["\(old), \(requested), []"]
                )
            }
        }
    }

    private func reportBudget(_ over: [String], in run: HarnessWindow) {
        guard !over.isEmpty else { return }
        let layout = run.viewWork.allWork.sorted { $0.key < $1.key }
            .filter { $0.value.laidOut > 0 }
            .map { name, work in
                "\(name): \(work.sizes) sizes, \(work.placements) placements, \(work.count(of: .alignment)) alignments"
            }
        Issue.record("\((over + layout).joined(separator: "\n"))")
    }

    private struct Entry: Sendable {
        let filter: BridgePendingFilter
        let name: String
        let titles: [String]

        var menuTitle: String { "\(name) (\(titles.count))" }
    }

    private static let titles = (1...7).map { "Release 0\($0)" }
    private static let entries: [Entry] = [
        .init(filter: .all, name: "All", titles: titles),
        .init(
            filter: .needsYou,
            name: "Needs you",
            titles: Array(titles[0..<4])
        ),
        .init(filter: .inProgress, name: "In progress", titles: []),
        .init(filter: .identified, name: "Identified", titles: [titles[4]]),
        .init(filter: .unmatched, name: "Unmatched", titles: [titles[5]]),
        .init(filter: .notLookedUp, name: "Not looked up", titles: [titles[6]]),
    ]

    private static let entriesFixture: FakeImportList.Fixture = {
        let entries = Self.entries
        let rows = [
            ImportListFixture.item(
                "Release 01",
                badge: .init(
                    says: .needsYou(reason: .notFound),
                    tone: .attention
                )
            ),
            ImportListFixture.item(
                "Release 02",
                badge: .init(
                    says: .lookupError,
                    tone: .failure
                )
            ),
            ImportListFixture.item(
                "Release 03",
                badge: .init(
                    says: .error,
                    tone: .failure
                )
            ),
            ImportListFixture.item(
                "Release 04",
                badge: .init(
                    says: .importError,
                    tone: .failure
                )
            ),
            ImportListFixture.item(
                "Release 05",
                reading: .identified(
                    album: .titleAlone(title: "Release 05"),
                    records: []
                )
            ),
            ImportListFixture.item(
                "Release 06",
                reading: .prefilled(
                    album: .titleAlone(title: "Release 06")
                )
            ),
            ImportListFixture.item("Release 07"),
        ]
        let byTitle = Dictionary(uniqueKeysWithValues: zip(titles, rows))
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: entries.map {
                .init(
                    filter: $0.filter,
                    count: UInt32($0.titles.count),
                    selectable: !$0.titles.isEmpty
                )
            },
            list: { request in
                guard
                    let entry = entries.first(where: {
                        $0.filter == request.view.pendingFilter
                    })
                else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "Unexpected Found filter in the fixture."
                    )
                }
                let titles =
                    request.view.order == .pathDescending
                    ? Array(entry.titles.reversed()) : entry.titles
                let rows = try titles.map { title in
                    guard let row = byTitle[title] else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The Found fixture has no row titled \(title)."
                        )
                    }
                    return row
                }
                return .init(
                    rows: rows,
                    count: .init(
                        rows: UInt64(rows.count),
                        narrowed: entry.filter == .all
                            ? nil : .init(shown: UInt32(rows.count), total: 7),
                        tabs: .init(pending: 7, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }()
}
