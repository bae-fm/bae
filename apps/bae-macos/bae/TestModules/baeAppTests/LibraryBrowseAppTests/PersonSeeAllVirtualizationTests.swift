import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Person page See all virtualization")
struct PersonSeeAllVirtualizationTests {
    /// Core caps neither a person's work count nor their credits, so opening
    /// the whole list of a prolific composer's works must not mount — and
    /// must not start a cover load for — the rows hundreds of slots below
    /// the viewport.
    @MainActor
    @Test("only rows near the viewport ask for their cover")
    func loadsOnlyNearTheViewport() async throws {
        let recorder = CoverRequestRecorder()
        let imageStore = ImageStore(
            fetchLibraryImageBytes: { ref, _ in
                await recorder.record(ref.id)
                return nil
            }
        )
        let uiStore = UiStore()
        let works = Self.manyWorks(5_000)
        let reads = PersonReads.fixed(
            head: BridgePersonHead(
                personId: "composer-0",
                name: "Composer Name",
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            ),
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .works,
                    count: 5_000,
                    shown: 5,
                    most: 5,
                    showsSeeAll: true
                )
            ],
            works: works
        )
        let size = NSSize(width: 620, height: 720)
        try await SnapshotTestSupport.withHostedWindow(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(personId: "composer-0", section: .works),
                headReader: PersonHeadReader(),
                list: nil,
                columns: nil
            )
            .environment(BugReports.recording())
            .environment(Library(personReads: reads))
            .environment(uiStore)
            .environment(imageStore),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // The mounted rows start their cover loads in tasks of their own.
            // Wait for the first to reach the store, then let the tree settle so
            // the rest of the mounted rows' loads land before they are counted.
            try await Wait.until { !recorder.requested.isEmpty }
            try await SnapshotTestSupport.settle(host)

            // 720pt of ~56pt rows is about thirteen visible rows, and the lazy
            // stack prepares a modest buffer past the viewport. 100 leaves room
            // for that buffer while still failing a mount of the whole works list.
            #expect(!recorder.requested.isEmpty)
            #expect(recorder.requested.count < 100)
        }
    }

    /// The offset at which the see-all list stands scrolled.
    private static let scrolled: CGFloat = 700

    @MainActor
    @Test("Rows that arrive above leave the top row in place")
    func rowsThatArriveAboveLeaveTheTopRowInPlace() async throws {
        let ids = (1...100).map { String(format: "Work %03d", $0) }
        let works = ChangingList(ids) { id in
            BridgeListedWork.credited(
                work: BridgePersonWork(
                    id: Int64(id.hashValue),
                    work: BridgeWorkSummary(
                        workId: id,
                        title: id,
                        composerNames: "Composer Name",
                        representativeCover: nil
                    ),
                    part: false,
                    pageWorkId: id
                )
            )
        }
        await works.load()

        try await Self.expectTopKept(
            of: .works(works.list),
            section: .works,
            naming: "Work 016"
        ) {
            let added = (1...3).map { "Added \($0)" }
            works.deliver(added + ids)
            works.count(added.count + ids.count)
            try await works.taken()
        }
        #expect(works.reports.value.last?.keepsTopRow == true)
    }

    /// One tile moves the top one along its line, and a whole line of them
    /// moves it a line down.
    @MainActor
    @Test(
        "Tiles that arrive above leave the top row in place",
        arguments: [1, columns]
    )
    func tilesThatArriveAboveLeaveTheTopRowInPlace(count: Int) async throws {
        let ids = (1...100).map { String(format: "Album %03d", $0) }
        let albums = ChangingList(ids) { id in
            BridgeListedAlbum.held(
                album: BridgeAlbumAppearance(
                    album: makeBridgeAlbum(
                        id: id,
                        title: id,
                        artistNames: "Artist",
                        primaryReleaseId: "release-\(id)"
                    ),
                    primaryReleaseUnplayable: false,
                    displayArtistLine: nil
                )
            )
        }
        await albums.load()

        try await Self.expectTopKept(
            of: .albums(albums.list),
            section: .albums,
            naming: "Album \(String(format: "%03d", 4 * Self.columns + 1))",
            scrolling: count == Self.columns
        ) {
            let added = (1...count).map { "Added \($0)" }
            albums.deliver(added + ids)
            albums.count(added.count + ids.count)
            try await albums.taken()
        }
        #expect(albums.reports.value.last?.keepsTopRow == true)
    }

    private static let size = NSSize(width: 620, height: 720)
    private static let columns = MacArtistAlbumGrid.columns(in: size.width)

    /// Shows `list` as the whole list of `section`, scrolls it, and expects
    /// the element named `words` to stay as far down as it is as `arrive`
    /// changes the list, which takes `scrolling` the list or not.
    @MainActor
    private static func expectTopKept(
        of list: PersonSectionList,
        section: BridgePersonSectionKind,
        naming words: String,
        scrolling: Bool = true,
        arrive: @MainActor () async throws -> Void
    ) async throws {
        let bugs = RecordingBugReporter()
        try await SnapshotTestSupport.withHostedWindow(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(personId: "person-0", section: section),
                headReader: PersonHeadReader(),
                list: list,
                columns: columns
            )
            .environment(BugReports(bugs))
            .environment(
                Library(
                    personReads: PersonReads.fixed(
                        head: BridgePersonHead(
                            personId: "person-0",
                            name: "Person Name",
                            picture: nil,
                            alsoKnownAs: nil,
                            linked: [],
                            unlinked: []
                        ),
                        sections: []
                    )
                )
            )
            .environment(UiStore())
            .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil })),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            try await scroll.wheel(to: scrolled)
            try await SnapshotTestSupport.settle(host)
            let top = try window.elementFrame(words)

            try await arrive()
            try await SnapshotTestSupport.settle(host)

            #expect((scroll.contentView.bounds.minY > scrolled) == scrolling)
            #expect(try window.elementFrame(words).minY == top.minY)
        }
        #expect(bugs.operations.isEmpty)
    }

    /// `count` work rows, each with a cover of its own, so a mounted row shows
    /// up as a distinct image request.
    private static func manyWorks(_ count: Int) -> [BridgePersonWork] {
        (0..<count)
            .map { (index: Int) -> BridgePersonWork in
                BridgePersonWork(
                    id: Int64(index),
                    work: BridgeWorkSummary(
                        workId: "work-\(index)",
                        title: "Work Title \(index + 1)",
                        composerNames: "Composer Name",
                        representativeCover: BridgeImageRef(
                            id: "cover-\(index)",
                            version: "1",
                            imageType: .cover
                        )
                    ),
                    part: false,
                    pageWorkId: "work-\(index)"
                )
            }
    }

    /// Every library image the hosted pane's rows asked the store to load.
    @MainActor
    @Observable
    final class CoverRequestRecorder {
        private(set) var requested: Set<String> = []

        func record(_ imageId: String) {
            requested.insert(imageId)
        }
    }
}
