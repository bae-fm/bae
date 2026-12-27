import FakeCore
import XCTest

@testable import baeAppTestSupport

/// Another device deletes the playlist whose page the person has open. Core's
/// entries read answers first, with the head's answer still owed.
///
/// Spec, §5.3 *Playlists*: if the playlist is deleted elsewhere while it is
/// open, the page says it is no longer in the library.
final class PlaylistDeletedElsewhereSaysSoTests: HostedTestCase {
    @MainActor
    func testTheEntriesAnswerSaysThePlaylistIsGone() async throws {
        let playlists = FakePlaylistState.household()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.toEditId,
            over: FakeLibrary(playlists: playlists),
            for: self
        )
        let line = try XCTUnwrap(screen.fake)
        playlists.remove(FakePlaylistState.toEditId)
        XCTAssertTrue(line.handOn(read: "PlaylistEntriesSubscription"))
        try await screen.untilSettled("the app to take the answer", handingOnAnswers: false)
        XCTAssertNotNil(screen.find(.text("This playlist is not in your library anymore.")))
    }
}
