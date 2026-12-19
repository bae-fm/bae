import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The album page shows the fake's new rating after the menu sends the rating
/// for the chosen album or track. Each test starts at the rating it changes.
@MainActor
@Suite("Rating from an album's page", .serialized)
struct AlbumPageRatingTests {
    @Test("Stars chosen in the album menu's Rate show on the page")
    func ratingTheAlbumShowsItsStars() async throws {
        try await changeStars(
            .rateAlbum,
            from: nil,
            to: .four,
            visible: "4 of 5 stars"
        )
    }

    @Test("Clear rating in the album menu's Rate takes the stars off the page")
    func clearingTheAlbumsRatingTakesItsStarsOff() async throws {
        try await changeStars(
            .clearAlbumRating,
            from: .three,
            to: nil,
            visible: "3 of 5 stars"
        )
    }

    @Test("Add heart in the album's menu shows a heart on the page")
    func heartingTheAlbumShowsAHeart() async throws {
        try await changeHeart(.heartAlbum, to: true)
    }

    @Test("Remove heart in the album's menu takes the heart off the page")
    func unheartingTheAlbumTakesTheHeartOff() async throws {
        try await changeHeart(.unheartAlbum, to: false)
    }

    @Test("Stars chosen in a track menu's Rate show on its row")
    func ratingATrackShowsItsStars() async throws {
        try await changeStars(
            .rateTrack,
            track: 0,
            from: nil,
            to: .four,
            visible: "4 of 5 stars"
        )
    }

    @Test("Clear rating in a track menu's Rate takes the stars off its row")
    func clearingATracksRatingTakesItsStarsOff() async throws {
        try await changeStars(
            .clearTrackRating,
            track: 1,
            from: .three,
            to: nil,
            visible: "3 of 5 stars"
        )
    }

    @Test("Add heart in a track's menu shows a heart on its row")
    func heartingATrackShowsAHeart() async throws {
        try await changeHeart(.heartTrack, track: 2, to: true)
    }

    @Test("Remove heart in a track's menu takes the heart off its row")
    func unheartingATrackTakesTheHeartOff() async throws {
        try await changeHeart(.unheartTrack, track: 3, to: false)
    }

    private func changeStars(
        _ interaction: Interaction,
        track: Int? = nil,
        from before: BridgeStars?,
        to after: BridgeStars?,
        visible label: String
    ) async throws {
        let next: FakeAlbumChange =
            track == nil
            ? .rating(albumStars(after)) : .trackRating(.stars(mine: after))
        try await WindowAlbum.open(
            rating: albumStars(track == nil ? before : nil),
            trackRating: .stars(mine: track == nil ? nil : before),
            change: next
        ) { run, _ in
            try await run.checkRating(
                interaction,
                track: track,
                visible: (label, before != nil),
                call: RecordedCall(
                    "setRating",
                    "\(target(track)), \(String(describing: after))"
                )
            ) {
                try await run.chooseInMenu("Rate")
                try await run.chooseInMenu(
                    after == nil ? "Clear rating" : label
                )
            }
        }
    }

    private func changeHeart(
        _ interaction: Interaction,
        track: Int? = nil,
        to hearted: Bool
    ) async throws {
        let next: FakeAlbumChange =
            track == nil
            ? .rating(albumHeart(hearted))
            : .trackRating(.heart(hearted: hearted))
        try await WindowAlbum.open(
            rating: track == nil ? albumHeart(!hearted) : albumStars(nil),
            trackRating: track == nil
                ? .stars(mine: nil) : .heart(hearted: !hearted),
            systems: .init(
                albums: track == nil ? .heart : .stars,
                tracks: track == nil ? .stars : .heart,
                canChange: true
            ),
            change: next
        ) { run, _ in
            try await run.checkRating(
                interaction,
                track: track,
                visible: ("Hearted", !hearted),
                call: RecordedCall(
                    "setHearted",
                    "\(target(track)), \(hearted)"
                )
            ) {
                try await run.chooseInMenu(
                    hearted ? "Add heart" : "Remove heart"
                )
            }
        }
    }

    private func target(_ track: Int?) -> BridgeRatingTarget {
        track.map { .track(id: WindowAlbum.trackId($0)) }
            ?? .album(id: WindowAlbum.albumId)
    }

    private func albumStars(_ stars: BridgeStars?) -> BridgeAlbumRating {
        .stars(mine: stars, raters: stars == nil ? nil : [.you])
    }

    private func albumHeart(_ hearted: Bool) -> BridgeAlbumRating {
        .heart(hearted: hearted, hearters: hearted ? [.you] : nil)
    }
}

extension GridWindow {
    fileprivate func checkRating(
        _ interaction: Interaction,
        track: Int?,
        visible: (label: String, before: Bool),
        call: RecordedCall,
        choose: () async throws -> Void
    ) async throws {
        try await openPage(of: WindowAlbum.title)
        let title = track.map { WindowAlbum.tracks[$0] }
        func words() throws -> [String] {
            if let title { return try rowNames(title) }
            return try pageWords()
        }
        #expect(try words().contains(visible.label) == visible.before)
        try await withKeyFocus {
            try await checkAlbumInteraction(interaction, call: call) {
                if let title {
                    let row = try await pageText(title)
                    try rightClick(at: row.center)
                }
                else {
                    try click(centerOf: try pageControl("Album options"))
                }
                try await choose()
            }
        }
        #expect(try words().contains(visible.label) != visible.before)
    }
}
