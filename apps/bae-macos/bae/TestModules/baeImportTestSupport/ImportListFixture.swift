import AppKit
import BaeKit
import FakeCore
import Foundation
import MacComponents
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
enum ImportListFixture {
    private nonisolated static let path = "/imports"
    static let watched = BridgeWatchedFolder(
        path: Data(path.utf8),
        pathText: path,
        name: "Imports"
    )

    /// Opens the Import screen over a fake core in a window that can become
    /// key unless `takesKey` is false (`HarnessWindow.open`).
    static func open(
        takesKey: Bool = true,
        answers: FakeImportList.Fixture = fixture,
        pictureBytes: Data? = nil,
        prepare: (FakeImport) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            takesKey: takesKey,
            handle: handle(
                answers: answers,
                pictureBytes: pictureBytes,
                prepare: prepare
            )
        ) {
            window
        } _: { run in
            // The main window shows the Import screen on the Import section.
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await body(run)
        }
    }

    /// The Import screen as the main window hosts it, which presents the
    /// app's sheets, such as the pane's cover picker.
    static var window: some View {
        MacImportWindow()
            .sheetStack()
    }

    /// A fake core whose import list answers `answers`, over one watched
    /// folder, whose artist searches answer `people`, whose pictures are
    /// `pictureBytes`, and whose library holds `albumPages`.
    static func handle(
        answers: FakeImportList.Fixture = fixture,
        people: FakePeopleState? = nil,
        pictureBytes: Data? = nil,
        albumPages: [FakeAlbumPage] = [],
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil,
        prepare: (FakeImport) -> Void = { _ in }
    ) -> FakeAppHandle {
        let handle = FakeAppHandle(
            albumRows: albumPages.map(\.appearance),
            albumPages: albumPages,
            people: people,
            gallery: gallery,
            pictureBytes: pictureBytes
        )
        handle.fakeImport.folders.change {
            $0.statuses = [
                .init(
                    folder: watched,
                    status: .complete(onNetworkVolume: false)
                )
            ]
        }
        handle.fakeImport.list.fixture.change { $0 = answers }
        prepare(handle.fakeImport)
        return handle
    }

    static func request(
        _ filter: BridgePendingFilter = .all,
        tab: BridgeTriageTab = .pending,
        text: String = "",
        order: BridgeImportListOrder,
        folds: BridgeImportListFolds = .only(groups: [])
    ) -> BridgeImportListRequest {
        .init(
            view: .init(
                tab: tab,
                filterText: text,
                pendingFilter: filter,
                order: order
            ),
            folds: folds
        )
    }

    static let fixture: FakeImportList.Fixture = {
        let needsYou = item(
            "Release 01",
            badge: .init(
                says: .needsYou(reason: .notFound),
                tone: .attention
            )
        )
        let second = item("Release 02")
        let third = item("Release 03")
        let rows = [needsYou, second, third]
        return FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [
                .init(filter: .all, count: 3, selectable: true),
                .init(filter: .needsYou, count: 1, selectable: true),
                .init(filter: .inProgress, count: 0, selectable: false),
                .init(filter: .identified, count: 0, selectable: false),
                .init(filter: .unmatched, count: 0, selectable: false),
                .init(filter: .notLookedUp, count: 2, selectable: true),
            ],
            list: { request in
                let shown: [BridgeImportListItem]
                let view = request.view
                switch (view.tab, view.pendingFilter, view.filterText) {
                case (.pending, .all, ""):
                    shown =
                        view.order == .pathDescending
                        ? [third, second, needsYou] : rows
                case (.pending, .all, "2"):
                    shown = [second]
                case (.pending, .needsYou, ""):
                    shown = [needsYou]
                case (.pending, .all, "9"), (.skipped, .all, ""),
                    (.done, .all, ""):
                    shown = []
                default:
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "Unexpected import list request: \(request)"
                    )
                }
                let count = UInt32(shown.count)
                return .init(
                    rows: shown,
                    count: .init(
                        rows: UInt64(count),
                        narrowed: view.pendingFilter == .all
                            && view.filterText.isEmpty
                            ? nil : .init(shown: count, total: 3),
                        tabs: .init(pending: 3, done: 0, skipped: 0)
                    )
                )
            },
            change: { before, after, _ in
                let opening: BridgeImportListOpening =
                    before.view.order == after.view.order
                    ? .top : .inPlace(position: nil)
                return .init(opening: opening, left: [])
            }
        )
    }()

    /// The list while bae watches no folder, which shows the empty state.
    static let unwatched = FakeImportList.Fixture(
        summary: .init(hasWatchedFolders: false, hasGroups: false),
        entries: [],
        list: { _ in
            .init(
                rows: [],
                count: .init(
                    rows: 0,
                    narrowed: nil,
                    tabs: .init(pending: 0, done: 0, skipped: 0)
                )
            )
        },
        change: { _, _, _ in .init(opening: .top, left: []) }
    )

    /// Takes away the folder `handle` watches.
    static func unwatch(_ fake: FakeImport) {
        fake.folders.change { $0.statuses = [] }
    }

    nonisolated static func key(for title: String) -> Data {
        Data("\(path)/\(title)".utf8)
    }

    /// A list whose Skipped tab holds `folders`, each of which failed
    /// validation.
    static func skipped(
        _ folders: [BridgeInvalidCandidate]
    ) -> FakeImportList.Fixture {
        let rows = folders.map { PreviewData.invalidItem($0) }
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { request in
                let shown = request.view.tab == .skipped ? rows : []
                return .init(
                    rows: shown,
                    count: .init(
                        rows: UInt64(shown.count),
                        narrowed: nil,
                        tabs: .init(
                            pending: 0,
                            done: 0,
                            skipped: UInt32(folders.count)
                        )
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }

    /// The list's table in `run`'s window.
    static func table(in run: HarnessWindow) throws -> ImportCandidateTableView
    {
        let content = try #require(run.window.contentView)
        return try #require(
            content.firstDescendant(ofType: ImportCandidateTableView.self)
        )
    }

    static func invalidCandidate(
        _ name: String,
        tags: BridgeSkippedTags? = nil,
        separable: Bool = false
    ) -> BridgeInvalidCandidate {
        let key = key(for: name)
        return .init(
            candidateKey: key,
            folderPath: key,
            sourceFolderName: name,
            watchedFolderPath: watched.path,
            separable: separable,
            reason: .noValidAudio,
            tags: tags,
            cover: nil
        )
    }

    static func item(
        _ title: String,
        badge: BridgeRowBadge? = nil,
        group: BridgeImportGroupMember? = nil,
        reading: BridgeTriageReading = .unidentified,
        offers: [BridgeSelectionOffer] = []
    )
        -> BridgeImportListItem
    {
        .candidate(
            stableKey: title,
            row: .init(
                candidateKey: key(for: title),
                folderName: title,
                watchedFolderPath: watched.path,
                actionable: true,
                placement: .pending,
                live: .init(
                    identifying: nil,
                    offers: offers,
                    badge: badge,
                    status: nil
                ),
                cover: nil,
                importStatus: nil,
                metadataProvenance: nil,
                reading: reading
            ),
            group: group
        )
    }
}

extension HarnessWindow {
    func importRequest() throws -> BridgeImportListRequest {
        try #require(handle.fakeImport.list.countRequests.all.last)
    }

    func openImportMenu(showing title: String) async throws {
        try openImportMenu(importMenu())
        try await settled("the import menu to show \(title)") {
            OpenMenu.line(title) != nil
        }
    }

    func checkedImportOrder() throws -> BridgeImportListOrder {
        let choices: [(String, BridgeImportListOrder)] = [
            ("Newest first", .newestFirst),
            ("Oldest first", .oldestFirst),
            ("Folder name (A–Z)", .pathAscending),
            ("Folder name (Z–A)", .pathDescending),
        ]
        let chosen = choices.first {
            (OpenMenu.line($0.0)?.accessibilityValue() as? Int) == 1
        }
        return try #require(
            chosen?.1,
            "The import menu marks its current order."
        )
    }

    func importMenu() throws -> AccessibilityTree.Node {
        try control(
            "Sorting, filtering and watched folders",
            as: .popUpButton
        )
    }

    func openImportMenu(_ menu: AccessibilityTree.Node) throws {
        try click(centerOf: menu)
    }

    /// The one view change asked since the first `count` of them.
    func expectViewChange(
        _ before: BridgeImportListRequest,
        _ after: BridgeImportListRequest,
        after count: Int
    ) {
        let asked = [before, after].map(FakeImportList.recorded)
        #expect(
            Array(calls("importList.viewChange").dropFirst(count))
                == ["\(asked[0]), \(asked[1]), []"]
        )
    }

    func expectImportReads(_ request: BridgeImportListRequest) {
        #expect(
            calls("importList.subscribeListCount").last
                == FakeImportList.recorded(request)
        )
        #expect(
            calls("importList.subscribeListView").last?
                .hasPrefix("\(FakeImportList.recorded(request)), ")
                == true
        )
    }
}
