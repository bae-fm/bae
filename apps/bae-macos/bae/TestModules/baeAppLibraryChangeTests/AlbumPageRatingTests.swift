import AppKit
import BaeKit
import BaeKitServices
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person rates an album and a track from an open album's page, in a
/// window of the running app, under each rating system that offers it. Each
/// test checks what the page then shows of the rating, and each view's work
/// against its budget.
///
/// Spec, §5.3, *Ratings* and *Rating systems*: under Stars the album's menu
/// and a track's offer Rate with five stars down to one and Clear rating, a
/// rated album shows its number and a star, and a track's row its stars;
/// under Heart the menus offer Add heart or Remove heart and show a heart.
@MainActor
@Suite("Rating from an album's page", .serialized)
struct AlbumPageRatingTests {
    @Test("Stars chosen in the album menu's Rate show on the page")
    func ratingTheAlbumShowsItsStars() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.rated)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.rateAlbum) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Rate")
                    try await run.chooseInMenu("4 of 5 stars")
                }
                #expect(try run.pageWords().contains("4 of 5 stars"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Clear rating in the album menu's Rate takes the stars off the page")
    func clearingTheAlbumsRatingTakesItsStarsOff() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.ratingCleared)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try run.click(centerOf: options)
                try await run.chooseInMenu("Rate")
                try await run.chooseInMenu("3 of 5 stars")
                try await run.settled("the page to show the rating") {
                    try run.pageWords().contains("3 of 5 stars")
                }
                let rated = try run.pageControl("Album options")
                let over = try await run.overBudget(.clearAlbumRating) {
                    try run.click(centerOf: rated)
                    try await run.chooseInMenu("Rate")
                    try await run.chooseInMenu("Clear rating")
                }
                #expect(try !run.pageWords().contains("3 of 5 stars"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Add heart in the album's menu shows a heart on the page")
    func heartingTheAlbumShowsAHeart() async throws {
        try await hearts(.albums) { run in
            try await run.openPage(of: PageAlbum.hearted)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.heartAlbum) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Add heart")
                }
                #expect(try run.pageWords().contains("Hearted"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Remove heart in the album's menu takes the heart off the page")
    func unheartingTheAlbumTakesTheHeartOff() async throws {
        try await hearts(.albums) { run in
            try await run.openPage(of: PageAlbum.unhearted)
            try await run.withKeyFocus {
                try run.click(centerOf: try run.pageControl("Album options"))
                try await run.chooseInMenu("Add heart")
                try await run.settled("the page to show a heart") {
                    try run.pageWords().contains("Hearted")
                }
                let options = try run.pageControl("Album options")
                let over = try await run.overBudget(.unheartAlbum) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Remove heart")
                }
                #expect(try !run.pageWords().contains("Hearted"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Stars chosen in a track menu's Rate show on its row")
    func ratingATrackShowsItsStars() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.trackRated)
            let track = run.tracks(of: PageAlbum.trackRated)[0]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                let over = try await run.overBudget(.rateTrack) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Rate")
                    try await run.chooseInMenu("4 of 5 stars")
                }
                #expect(try run.rowNames(track).contains("4 of 5 stars"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Clear rating in a track menu's Rate takes the stars off its row")
    func clearingATracksRatingTakesItsStarsOff() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.trackRated)
            let track = run.tracks(of: PageAlbum.trackRated)[1]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Rate")
                try await run.chooseInMenu("3 of 5 stars")
                try await run.settled("the row to show the rating") {
                    try run.rowNames(track).contains("3 of 5 stars")
                }
                let over = try await run.overBudget(.clearTrackRating) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Rate")
                    try await run.chooseInMenu("Clear rating")
                }
                #expect(try !run.rowNames(track).contains("3 of 5 stars"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Add heart in a track's menu shows a heart on its row")
    func heartingATrackShowsAHeart() async throws {
        try await hearts(.tracks) { run in
            try await run.openPage(of: PageAlbum.trackRated)
            let track = run.tracks(of: PageAlbum.trackRated)[2]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                let over = try await run.overBudget(.heartTrack) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add heart")
                }
                #expect(try run.rowNames(track).contains("Hearted"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Remove heart in a track's menu takes the heart off its row")
    func unheartingATrackTakesTheHeartOff() async throws {
        try await hearts(.tracks) { run in
            try await run.openPage(of: PageAlbum.trackRated)
            let track = run.tracks(of: PageAlbum.trackRated)[3]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Add heart")
                try await run.settled("the row to show a heart") {
                    try run.rowNames(track).contains("Hearted")
                }
                let over = try await run.overBudget(.unheartTrack) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Remove heart")
                }
                #expect(try !run.rowNames(track).contains("Hearted"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A window in which the library rates `items` with a heart, for the
    /// length of `body`.
    private func hearts(
        _ items: BridgeRatedItems,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        let store = try await AppHostedWindow.store(RatingSystemsStore.self)
        try await choose(.heart, for: items, in: store)
        do {
            try await GridWindow.open(.landscape, body)
        }
        catch {
            try await choose(.stars, for: items, in: store)
            throw error
        }
        try await choose(.stars, for: items, in: store)
    }

    private func choose(
        _ system: BridgeRatingSystem,
        for items: BridgeRatedItems,
        in store: RatingSystemsStore
    ) async throws {
        store.choose(items, system)
        try await Wait.until("the library to rate \(items) with \(system)") {
            store.pending[items] == nil
        }
    }
}
