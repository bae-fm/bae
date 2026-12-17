import XCTest

@testable import baeAppTestSupport

/// The paths between the app's screens and the real core, on the library the
/// run's fixture writes (apps/bae-ios/hosted-tests-library.py). Each test waits for
/// its result on the screen and counts no work.
final class OpenLibrarySmokeTests: HostedTestCase {
    /// Core's reads reach the screen: the grid shows the fixture's albums.
    @MainActor
    func testTheGridShowsTheFixturesAlbums() async throws {
        let screen = try await HostedScreen.library(for: self)
        _ = try await screen.element(.button("Low Tide Hours, Mara Quill"))
        _ = try await screen.element(.button("Paper Lanterns, The Cold Assassins"))
    }

    /// A write and its update: a rating reaches core, and the page shows the
    /// rating that core's live read answers.
    @MainActor
    func testARatingReachesCoreAndThePageShowsIt() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Paper Lanterns, The Cold Assassins"))
        _ = try await screen.element(.button("Album options"))
        let rated = HostedQuery.image("4 of 5 stars")
        XCTAssertNil(screen.find(rated))
        try await screen.tap(.button("Album options"))
        try await screen.tap(.button("Rate"))
        // A menu row may read its VoiceOver label or its stars.
        let four = HostedQuery.button("4 of 5 stars")
        let drawn = HostedQuery.button("★★★★☆")
        try await screen.wait(for: "the 4-star row") {
            screen.find(four) != nil || screen.find(drawn) != nil
        }
        try await screen.tap(screen.find(four) != nil ? four : drawn)
        _ = try await screen.element(rated)
    }

    /// Playback's commands and its updates: Play on the page of the playing
    /// album, the only album of the fixture with audio, starts it from its
    /// first track, and the now playing bar shows the track and offers Pause.
    @MainActor
    func testPlayStartsTheAlbumAndTheBarShowsItsTrack() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(
            .button(starting: "\(FixturePlaying.album), \(FixturePlaying.artist)")
        )
        try await screen.tap(.button("Play"))
        _ = try await screen.element(.button("Pause"))
        _ = try await screen.element(
            .button(
                starting: "Now playing, \(FixturePlaying.firstTrack) by \(FixturePlaying.artist)"
            )
        )
    }
}
