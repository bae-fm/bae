import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// VoiceOver's Move down and Move up on a row of the person's own playlist
/// move the entry one place, and the page shows the new order.
///
/// Spec, §5.3 *Playlists*: a screen reader offers Move up and Move down on
/// each of the owner's rows, each a move of one place.
final class PlaylistEntryMoveActionsTests: HostedTestCase {
    private static let first = HostedQuery.button(starting: "Harbor Lights")
    private static let second = HostedQuery.button(starting: "Second Floor")

    @MainActor
    func testMoveDownPutsTheEntryBelowTheNext() async throws {
        try await move(
            .moveEntryDown,
            "Move down",
            on: Self.first,
            moving: 0,
            beside: { .after(positionId: $0[1].positionId) }
        )
    }

    @MainActor
    func testMoveUpPutsTheEntryAboveTheOneBefore() async throws {
        try await move(
            .moveEntryUp,
            "Move up",
            on: Self.second,
            moving: 1,
            beside: { .before(positionId: $0[0].positionId) }
        )
    }

    /// Runs `action` on `row`, then checks that core was told to move entry
    /// `moving` beside the entry `beside` gives and that Second Floor's row is above Harbor
    /// Lights', as either move leaves them.
    @MainActor
    private func move(
        _ interaction: Interaction,
        _ action: String,
        on row: HostedQuery,
        moving: Int,
        beside: ([FakePlaylistState.Entry]) -> BridgeBesideEntry
    ) async throws {
        let state = FakePlaylistState.household()
        let playlist = FakePlaylistState.nightDriveId
        let entries = try XCTUnwrap(state.playlists.first { $0.id == playlist }).entries
        let library = FakeLibrary(playlists: state)
        let place = BridgeEntryPlace.beside(place: beside(entries))
        let screen = try await HostedScreen.playlistPage(playlist, over: library, for: self)
        let target = try await screen.element(row)
        try await screen.checkWork(interaction) {
            try target.activateAction(action)
        }
        XCTAssertEqual(
            library.calls(startingWith: "movePlaylistEntry"),
            [
                RecordedCall(
                    "movePlaylistEntry",
                    "\(playlist), \(entries[moving].positionId), \(place)"
                )
            ]
        )
        let harbor = try await screen.element(Self.first)
        let floor = try await screen.element(Self.second)
        XCTAssertLessThan(floor.frame.minY, harbor.frame.minY)
    }
}
