import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The album page shows the fake's new rating after the menu sends the rating
/// for the chosen album or track. A chosen heart draws from the click on,
/// after each answer of the fake. Each test starts at the rating it changes.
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

    @Test("Add heart in the album's menu draws a heart on the page once")
    func heartingTheAlbumDrawsAHeartOnce() async throws {
        try await changeHeart(.heartAlbum, to: true)
    }

    @Test("Remove heart in the album's menu takes the heart off the page once")
    func unheartingTheAlbumTakesTheHeartOffOnce() async throws {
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

    @Test("Add heart in a track's menu draws a heart on its row once")
    func heartingATrackDrawsAHeartOnce() async throws {
        try await changeHeart(.heartTrack, track: 2, to: true)
    }

    @Test("Remove heart in a track's menu takes the heart off its row once")
    func unheartingATrackTakesTheHeartOffOnce() async throws {
        try await changeHeart(.unheartTrack, track: 3, to: false)
    }

    @Test("Add heart in a playlist row's menu draws the choice once")
    func heartingAListedTrackDrawsTheChoiceOnce() async throws {
        let track = 2
        let title = PageAlbum.tracks[track]
        try await WindowAlbum.open(
            trackRating: .heart(hearted: false),
            systems: .init(albums: .stars, tracks: .heart, canChange: true),
            change: .trackRating(.heart(hearted: true)),
            rowPlaylistTracks: [track]
        ) { run, app in
            try await run.openPlaylistPage("Row Playlist")
            #expect(try !run.windowWords().contains("Hearted"))
            // The save waits, so that the menu is read while it runs.
            app.line.hold(call: "setHearted")
            var commands: [String] = []
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .heartListedTrack,
                    call: RecordedCall(
                        "setHearted",
                        "\(target(track)), true"
                    )
                ) {
                    try run.rightClick(at: try run.textFrame(title).center)
                    try await run.chooseInMenu("Add heart")
                }
                commands.append(try run.heartCommand(onRow: title))
                #expect(app.line.handOnHeld(call: "setHearted"))
                commands += try await run.drawnAtEachStep(
                    after: "setHearted"
                ) {
                    try run.heartCommand(onRow: title)
                }
            }
            #expect(
                commands.allSatisfy { $0 == "Remove heart" },
                "\(commands)"
            )
            #expect(try run.windowWords().contains("Hearted"))
        }
    }

    @Test("A heart that core refuses after the page closed shows why")
    func failingAHeartAfterThePageClosed() async throws {
        try await WindowAlbum.open(
            rating: albumHeart(false),
            systems: .init(albums: .heart, tracks: .stars, canChange: true)
        ) { run, app in
            app.handle.fakeSettings.heartSaveFailure =
                .Diagnostic(
                    category: .database,
                    detail: "the heart was refused"
                )
            try await run.openPage(of: PageAlbum.title)
            app.line.hold(call: "setHearted")
            try await run.withKeyFocus {
                let options = try run.pageControl("Album options")
                try run.click(centerOf: options)
                try await run.chooseInMenu("Add heart")
                let close = try run.pageControl("Close")
                let over = try await run.overBudget(
                    .leaving(.closeAlbumPageWhileSavingHeart)
                ) {
                    try run.click(centerOf: close)
                    try await run.settled("the page to close") {
                        run.showsDetail(of: nil)
                    }
                    #expect(run.questionPanel == nil)
                    try #require(app.line.handOnHeld(call: "setHearted"))
                    try await run.settled("the alert to show") {
                        run.questionPanel != nil
                    }
                }
                let alert = try #require(run.questionPanel)
                // The alert joins the last two words of each paragraph with a
                // no-break space.
                let words = try run.layerWords(in: alert)
                    .map { $0.replacingOccurrences(of: "\u{00a0}", with: " ") }
                #expect(
                    words.contains { $0.hasSuffix("the heart was refused") },
                    "\(words)"
                )
                #expect(run.calls("setHearted") == ["\(target(nil)), true"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.questionPanel == nil
                }
            }
        }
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
            var drawn: [Bool] = []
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
                drawn = try await run.drawnAtEachStep(after: "setHearted") {
                    try run.ratingWords(track: track).contains("Hearted")
                }
            }
            #expect(drawn.allSatisfy { $0 == hearted }, "\(drawn)")
        }
    }

    private func target(_ track: Int?) -> BridgeRatingTarget {
        track.map { .track(id: PageAlbum.trackId($0)) }
            ?? .album(id: PageAlbum.albumId)
    }

    private func albumStars(_ stars: BridgeStars?) -> BridgeAlbumRating {
        .stars(mine: stars, raters: stars == nil ? nil : [.you])
    }

    private func albumHeart(_ hearted: Bool) -> BridgeAlbumRating {
        .heart(hearted: hearted, hearters: hearted ? [.you] : nil)
    }
}

extension GridWindow {
    /// The words of the open page, or of its row of the track `track`.
    fileprivate func ratingWords(track: Int?) throws -> [String] {
        if let track { return try rowNames(PageAlbum.tracks[track]) }
        return try pageWords()
    }

    /// The heart command of the menu of the listed row `title`, which opens
    /// the menu and closes it again.
    fileprivate func heartCommand(onRow title: String) throws -> String {
        try rightClick(at: try textFrame(title).center)
        let listed = OpenMenu.titles()
        try HostedMenus.close()
        return try #require(
            listed.first { $0.hasSuffix("heart") },
            "the menu lists \(listed)"
        )
    }

    fileprivate func checkRating(
        _ interaction: Interaction,
        track: Int?,
        visible: (label: String, before: Bool),
        call: RecordedCall,
        choose: () async throws -> Void
    ) async throws {
        try await openPage(of: PageAlbum.title)
        let title = track.map { PageAlbum.tracks[$0] }
        #expect(
            try ratingWords(track: track).contains(visible.label)
                == visible.before
        )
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
        #expect(
            try ratingWords(track: track).contains(visible.label)
                != visible.before
        )
    }
}
