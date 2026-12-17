import BaeKit
import FakeCore
import SwiftUI
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents
@testable import IosLibrary
@testable import IosServices

/// The scrolls and drags that move a screen's parts on every frame. UIKit
/// reads each one, or SwiftUI reads it only where it changes a threshold, so
/// no frame of the motion makes SwiftUI run a view's body: the screen's views
/// count each body run (`CountsBody`) and the tests read the counts.
final class ScrollAndDragTests: HostedTestCase {
    /// How far one drag of a finger moves the content: a quarter of the
    /// screen's height.
    @MainActor
    private func drag(_ screen: HostedScreen) -> CGFloat {
        screen.window.bounds.height / 4
    }

    /// Scrolling the grouped grid while an artist's heading stays pinned over
    /// that artist's tiles runs no artist section's body.
    @MainActor
    func testScrollingUnderAPinnedHeadingRunsNoSectionBody() async throws {
        let artist = "Wilder Fenn"
        let rows = (1...16)
            .map { number in
                BridgeAlbumAppearance(
                    album: BridgeAlbum(
                        id: "grid-album-\(number)",
                        title: "Grid Album \(number)",
                        year: 2001,
                        isCompilation: false,
                        artistLine: .named(artist),
                        primaryReleaseId: "grid-release-\(number)",
                        cover: nil
                    ),
                    primaryReleaseUnplayable: false,
                    displayArtistLine: nil
                )
            }
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: rows,
                albumSections: [
                    BridgeLibraryBrowseSection(
                        id: "wilder-fenn",
                        title: artist,
                        image: nil,
                        firstPosition: 0,
                        albumCount: UInt64(rows.count),
                        artistLines: rows.map { _ in false }
                    )
                ]
            )
        )
        let browse = LibraryBrowse()
        browse.groupByArtist = true
        let screen = try await HostedScreen.fakeView(
            IosLibraryScreenContainer(browse: browse).environment(PlaybackScreens()),
            in: library,
            for: self
        )
        try await screen.untilSettled("the grouped grid to show") {
            screen.find(.button(artist)) != nil
        }

        // The first drag pins the first heading, which is one change of
        // what its section shows.
        try await screen.scroll(drag(screen))
        let pinned = try await screen.settledBodies(of: "GroupedSection")
        // Two shorter drags keep Ivo Dane's tiles under the heading, short
        // of where the grid builds the next artist's section.
        try await screen.scroll(drag(screen) / 2)
        try await screen.scroll(drag(screen) / 2)

        let after = try await screen.settledBodies(of: "GroupedSection")
        XCTAssertEqual(after, pinned)
    }

    /// Pulling the full player's card down and letting go before it closes
    /// runs no body of the full player.
    @MainActor
    func testPullingTheFullPlayerRunsNoBody() async throws {
        let screen = try await PlayerFixture.open(for: self, fullPlayer: true).screen
        let before = try await screen.settledBodies(of: "IosFullPlayerScreen")

        try await screen.pullFullPlayer(screen.window.bounds.height * 0.04)

        let after = try await screen.settledBodies(of: "IosFullPlayerScreen")
        XCTAssertEqual(after, before)
        XCTAssertNotNil(
            screen.find(HostedScreen.fullPlayerQueue),
            "a short pull leaves the player open"
        )
    }

    /// A long pull on the full player's card closes it.
    @MainActor
    func testALongPullClosesTheFullPlayer() async throws {
        let screen = try await PlayerFixture.open(for: self, fullPlayer: true).screen

        try await screen.pullFullPlayer(screen.window.bounds.height * 0.65)

        try await screen.gone(HostedScreen.fullPlayerQueue)
    }

    /// Dragging a pushed screen from its leading edge, and letting go before
    /// it closes, runs no body of the swipe back.
    @MainActor
    func testSwipingBackRunsNoBody() async throws {
        let track = HostedQuery.button(containing: AlbumPageFixture.trackTitle)
        let screen = try await albumPage(showing: track)
        let before = try await screen.settledBodies(of: "IosSwipeBack")

        try await screen.swipeBack(screen.window.bounds.width * 0.2)

        let after = try await screen.settledBodies(of: "IosSwipeBack")
        XCTAssertEqual(after, before)
        XCTAssertNotNil(screen.find(track), "a short swipe leaves the album open")
    }

    /// Scrolling a person's page under its bar runs no body of the bar's
    /// title, which fades in as the header goes.
    @MainActor
    func testScrollingAPersonPageRunsNoBarTitleBody() async throws {
        let person = PersonPageFixture.artistWithAlbums
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: PersonPageFixture.listedAlbums,
                people: FakePeopleState(persons: [person])
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: PersonPageFixture.artistId),
            showing: .button(starting: "Twelve Discs"),
            for: self
        )
        let before = try await screen.settledBodies(of: "IosBarSubjectTitleContent")

        // The page is shorter than the screen, so the drag stretches it, and
        // it springs back once the finger lets go: the bar names the person
        // while the finger holds the header out of sight, its title drawn
        // whole and read by VoiceOver. The title is read as the drag leaves
        // it, before a layout that no finger holds springs the page back.
        let title = try XCTUnwrap(screen.views(of: IosBarSubjectTitleView.self).first)
        try await screen.scroll(drag(screen))
        try await screen.scroll(drag(screen))
        XCTAssertEqual(title.alpha, 1, "the bar shows the person's name")
        XCTAssertTrue(title.isAccessibilityElement, "VoiceOver reads the bar's title")
        XCTAssertEqual(title.accessibilityLabel, PersonPageFixture.artist)

        let after = try await screen.settledBodies(of: "IosBarSubjectTitleContent")
        XCTAssertEqual(after, before)
        try await screen.settledTap(.button("Albums"))
    }

    /// Scrolls the page under the bar, whose title shows `name` once the
    /// header has gone and nothing before: the bar names the page's subject
    /// at the end of the drags, drawn whole and read by VoiceOver.
    @MainActor
    private func assertBarShowsSubjectOnceHeaderIsGone(
        _ screen: HostedScreen,
        name: String
    ) async throws {
        // The page on top, whose bar title comes after those under it.
        let title = try XCTUnwrap(screen.views(of: IosBarSubjectTitleView.self).last)
        let before = try await screen.settledBodies(of: "IosBarSubjectTitleContent")
        XCTAssertEqual(title.alpha, 0, "the bar shows nothing while the header shows")
        XCTAssertFalse(title.isAccessibilityElement)
        for _ in 0..<4 {
            try await screen.scroll(drag(screen))
        }
        XCTAssertEqual(title.alpha, 1, "the bar shows the subject once the header is gone")
        XCTAssertTrue(title.isAccessibilityElement, "VoiceOver reads the bar's title")
        XCTAssertEqual(title.accessibilityLabel, name)
        let after = try await screen.settledBodies(of: "IosBarSubjectTitleContent")
        XCTAssertEqual(after, before, "scrolling runs no body of the bar's title")
    }

    /// An album's page shows the album in the bar once its header has
    /// scrolled away, and nothing at the top.
    @MainActor
    func testAnAlbumPageShowsTheAlbumInTheBarOnceItsHeaderIsGone() async throws {
        let screen = try await albumPage(showing: .button(containing: AlbumPageFixture.trackTitle))
        try await assertBarShowsSubjectOnceHeaderIsGone(screen, name: AlbumPageFixture.album.title)
    }

    /// A work's page, opened from its composer's, shows the work in the bar
    /// once its header has scrolled away, and nothing again once a scroll
    /// back brings the header into view.
    @MainActor
    func testAWorksPageShowsTheWorkInTheBarOnlyWhileItsHeaderIsGone() async throws {
        let work = AlbumPageFixture.work
        let tracks = (1...12)
            .map { number in
                FakePlaylistState.listedTrack(id: "movement-\(number)", title: "Movement \(number)")
            }
        let library = FakeLibrary(works: [FakeWorkPage(work: work, tracks: tracks)])
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .work(id: work.workId),
            showing: .button(containing: "Movement 1"),
            for: self
        )

        try await assertBarShowsSubjectOnceHeaderIsGone(screen, name: work.title)
        for _ in 0..<4 {
            try await screen.scroll(-drag(screen), step: -8)
        }

        let title = try XCTUnwrap(screen.views(of: IosBarSubjectTitleView.self).last)
        XCTAssertEqual(title.alpha, 0, "the bar shows nothing once the header is back")
        XCTAssertFalse(title.isAccessibilityElement)
    }

    /// A playlist's page shows the playlist in the bar once its header has
    /// scrolled away, and nothing at the top.
    @MainActor
    func testAPlaylistPageShowsThePlaylistInTheBarOnceItsHeaderIsGone() async throws {
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: .withPlaylists(),
            for: self
        )
        try await assertBarShowsSubjectOnceHeaderIsGone(screen, name: "Night Drive")
    }

    @MainActor
    private func albumPage(showing track: HostedQuery) async throws -> HostedScreen {
        let page = AlbumPageFixture.page(extended: true)
        return try await HostedScreen.fakeLibrary(
            FakeLibrary(albums: [page]),
            opening: .album(id: page.album.id),
            showing: track,
            for: self
        )
    }
}
