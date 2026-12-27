import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens an album's page, which reads what it shows: a read fails
/// and they try it again, a read that failed answers again, they click another
/// card before the reads answer, they read the page with VoiceOver, and they
/// leave before Edit… opens the editor. Each test checks what the app then
/// shows, and each interaction each view's work against its budget.
///
/// Spec, §2.1: the release picker chooses the shown release; §6.4: a screen's
/// failed read of the library shows why in its place.
@MainActor
@Suite("Reading an album's page", .serialized)
struct AlbumPageReadingTests {
    private static let failure = BridgeError.Diagnostic(
        category: .network,
        detail: "offline"
    )

    @Test("A picked release whose read fails shows its error and Retry")
    func aFailedReadOfAPickedReleaseShowsItsError() async throws {
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            let segments = try run.elements(of: .tab).sorted { $0.x < $1.x }
            try #require(segments.count == 2)
            albums.releaseFailure.change { $0 = Self.failure }
            var over = try await run.overBudget(
                .albumDetail(.chooseReleaseThatFails)
            ) {
                try run.click(centerOf: segments[1])
            }
            #expect(try run.element(named: "Retry", as: .button) != nil)
            #expect(try !run.windowWords().contains(PageAlbum.track))

            albums.releaseFailure.change { $0 = nil }
            over += try await run.overBudget(.albumDetail(.retryAlbumPageRead))
            {
                try run.press("Retry")
            }
            #expect(try run.element(named: "Retry", as: .button) == nil)
            #expect(try run.windowWords().contains(PageAlbum.otherTrack))
            #expect(
                run.calls("albumRelease.setId").last
                    == "\(PageAlbum.request(release: PageAlbum.otherReleaseId))"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A page whose read fails shows its error, and Retry reads it again")
    func aFailedReadShowsItsErrorAndRetryReadsAgain() async throws {
        let handle = PageAlbum.fake()
        let albums = try #require(handle.albumArea)
        albums.releaseFailure.change { $0 = Self.failure }
        try await AlbumPageScreen.open(
            albumId: PageAlbum.albumId,
            handle: handle
        ) { run in
            #expect(try run.element(named: "Retry", as: .button) != nil)
            #expect(try !run.windowWords().contains(PageAlbum.track))

            albums.releaseFailure.change { $0 = nil }
            let over = try await run.overBudget(
                .albumDetail(.retryAlbumPageRead)
            ) {
                try run.press("Retry")
            }
            #expect(try run.element(named: "Retry", as: .button) == nil)
            #expect(try run.windowWords().contains(PageAlbum.track))
            #expect(
                run.calls("albumRelease.setId")
                    == Array(
                        repeating: "\(PageAlbum.request(release: nil))",
                        count: 2
                    )
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A read that answers after it failed shows the page again")
    func aReadThatAnswersAfterItFailedShowsThePageAgain() async throws {
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            albums.releaseFailure.change { $0 = Self.failure }
            albums.releaseChanged(albumId: PageAlbum.albumId)
            try await run.settled()
            #expect(try run.element(named: "Retry", as: .button) != nil)
            #expect(try !run.windowWords().contains(PageAlbum.track))

            albums.releaseFailure.change { $0 = nil }
            let over = try await run.overBudget(
                .albumDetail(.albumPageReadAgain)
            ) {
                albums.releaseChanged(albumId: PageAlbum.albumId)
            }
            #expect(try run.element(named: "Retry", as: .button) == nil)
            #expect(try run.windowWords().contains(PageAlbum.track))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Another card clicked before the page's reads answer opens that album, and the first opens again after a close"
    )
    func retargetsDuringAnAnswerClosesAndOpensAgain() async throws {
        let left = "Album 39"
        let shown = "Album 38"
        let reads = [
            "AlbumHeadSubscription", "AlbumReleaseChoicesSubscription",
            "AlbumReleaseSubscription", "AlbumTrackListSubscription",
        ]
        try await FakeApp.with(
            albums: FakeAlbumPage.runLibrary(),
            cover: FakeAlbumPage.runCover
        ) { app in
            try await GridWindow.open(.landscape, hosting: .library, on: app) {
                run in
                // The test hands on each of the page's four reads itself.
                for read in reads { app.line.hold(read: read) }
                _ = try await run.click(card: left)
                try await run.settled("\(left)'s reads to be made")
                #expect(!run.showsDetail(of: try run.albumId(of: left)))

                let over = try await run.overBudget(
                    .albumDetail(.openAlbumDetail)
                ) {
                    _ = try await run.click(card: shown)
                    try await run.settled("\(left)'s reads to end")
                    for read in reads {
                        try await run.handOn(read: read)
                    }
                    let id = try run.albumId(of: shown)
                    try await run.settled("\(shown)'s page to open") {
                        run.showsDetail(of: id)
                    }
                }
                let words = try run.pageWords()
                #expect(words.contains("\(shown) Track 1"))
                #expect(!words.contains("\(left) Track 1"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                let close = try run.pageControl("Close")
                _ = try await run.closingDetail {
                    try run.click(centerOf: close)
                }

                _ = try await run.click(card: left)
                try await run.settled("\(left)'s reads to be made again")
                for read in reads { try await run.handOn(read: read) }
                let id = try run.albumId(of: left)
                try await run.settled("\(left)'s page to open") {
                    run.showsDetail(of: id)
                }
                #expect(try run.pageWords().contains("\(left) Track 1"))
            }
        }
    }

    @Test("VoiceOver reads Close first, then the album's title and buttons")
    func aScreenReaderReadsCloseBeforeTheAlbumsControls() async throws {
        try await PageAlbum.open { run in
            let order = [
                "Close", PageAlbum.title, "Play", "Details", "Album options",
            ]
            let nodes = try run.nodes()
            let read = try order.map { name in
                try #require(
                    nodes.firstIndex {
                        $0.controlName == name || $0.textWords == name
                    },
                    "no element reads \(name)"
                )
            }
            #expect(read == read.sorted(), "read \(order) at \(read)")
        }
    }

    @Test("VoiceOver reads each column from its first track to its last")
    func aScreenReaderReadsEachColumnFromItsFirstTrack() async throws {
        // Nine tracks split five and four, and the first track's position is
        // one that no count of the rows gives.
        let pages = PageAlbum.releases {
            $0.listTracks(9)
            $0.trackList.trackGroups[0].tracks[0].positionText = "A1"
        }
        try await PageAlbum.open(pages: pages) { run in
            let words = try run.nodes().compactMap(\.textWords)
            let titles = (1...9).map { "Track Title \($0)" }
            #expect(words.filter(titles.contains) == titles)
            let first = try #require(words.firstIndex(of: "A1"), "\(words)")
            #expect(
                Array(words[first...].prefix(3))
                    == ["A1", "Track Title 1", "3:00"]
            )
        }
    }

    @Test(
        "Edit… chosen again, or a closed page, cancels the task that opens the editor"
    )
    func closingThePageDropsTheTaskOfEdit() async throws {
        let edit = EditorFixture.album.release.id
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            run.app.line.hold(call: "openReleaseEdit")
            try await run.chooseEdit(times: 1)
            try await run.chooseEdit(times: 2)
            // The second choice cancelled the first's call, which left the
            // line.
            #expect(
                run.app.line.waitingCalls.count {
                    $0.name == "openReleaseEdit"
                } == 1
            )

            let over = try await run.overBudget(
                .releaseEditor(.openLibraryReleaseEditor)
            ) {
                #expect(run.app.line.handOnHeld(call: "openReleaseEdit"))
            }
            #expect(run.window.attachedSheet != nil)
            #expect(run.calls("openReleaseEdit") == [edit, edit])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }

        let shown = AlbumPageScreen.Shown()
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            shown: shown
        ) { run in
            run.app.line.hold(call: "openReleaseEdit")
            try await run.chooseEdit(times: 1)
            let over = try await run.overBudget(
                .leaving(.closeAlbumPageWhileOpeningEditor)
            ) {
                shown.isShown = false
                try await run.settled("the page to close") { shown.hasClosed }
                #expect(
                    !run.app.line.waitingCalls.contains {
                        $0.name == "openReleaseEdit"
                    }
                )
            }
            #expect(run.window.attachedSheet == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension HarnessWindow {
    /// Chooses Edit… in the album's menu, and waits until the fake core holds
    /// `times` calls that open the editor.
    fileprivate func chooseEdit(times: Int) async throws {
        try await EditorFixture.openEditMenu(in: self)
        try OpenMenu.press("Edit…")
        try await settled("core to be asked for the editor \(times) times") {
            calls("openReleaseEdit").count == times
        }
    }
}
