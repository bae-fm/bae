import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// VoiceOver's Move down and Move up on a row of the person's own playlist
/// move the entry one place, and the page shows the new order.
///
/// Spec, §5.3 *Playlists*: a screen reader offers Move up and Move down on
/// each of the owner's rows, each a move of one place. The row stays in its
/// new place until the write returns, and then the page draws the entries as
/// stored.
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

    @MainActor
    func testAMoveThatFailsPutsTheEntryBack() async throws {
        try await move(
            .reportMoveEntryFailure,
            "Move down",
            on: Self.first,
            moving: 0,
            beside: { .after(positionId: $0[1].positionId) },
            refusal: BridgeError.Diagnostic(category: .database, detail: "Test move refusal")
        )
    }

    /// Runs `action` on `row` and holds the write, then lets it return.
    /// Checks that core was told to move entry `moving` beside the entry
    /// `beside` gives, and that the page read the entries once. While the
    /// write waits, Second Floor's row is above Harbor Lights', as either
    /// move leaves them. After it returns, the list draws what is stored: that
    /// order, or the order before the move when core refuses with `refusal`.
    @MainActor
    private func move(
        _ interaction: Interaction,
        _ action: String,
        on row: HostedQuery,
        moving: Int,
        beside: ([FakePlaylistState.Entry]) -> BridgeBesideEntry,
        refusal: BridgeError? = nil
    ) async throws {
        let state = FakePlaylistState.household()
        if let refusal {
            state.refuse(.moveEntry, with: refusal)
        }
        let playlist = FakePlaylistState.nightDriveId
        let entries = try XCTUnwrap(state.playlists.first { $0.id == playlist }).entries
        let library = FakeLibrary(playlists: state)
        let place = BridgeEntryPlace.beside(place: beside(entries))
        let screen = try await HostedScreen.playlistPage(playlist, over: library, for: self)
        let target = try await screen.element(row)
        let write = "movePlaylistEntry"
        library.line.hold(call: write)
        try await screen.checkWork(interaction) {
            try target.activateAction(action)
            try await screen.untilSettled("the move to be asked for") {
                !library.calls(startingWith: write).isEmpty
            }
            let harbor = try await screen.element(Self.first)
            let floor = try await screen.element(Self.second)
            XCTAssertLessThan(floor.frame.minY, harbor.frame.minY, "while the write waits")
            XCTAssertTrue(library.line.handOnHeld(call: write))
        }
        XCTAssertEqual(
            library.calls(startingWith: write),
            [
                RecordedCall(
                    write,
                    "\(playlist), \(entries[moving].positionId), \(place)"
                )
            ]
        )
        XCTAssertEqual(
            library.calls(startingWith: "playlistEntries.setId"),
            [RecordedCall("playlistEntries.setId", playlist)]
        )
        if case .Diagnostic(_, let detail, _) = refusal {
            // The alert with the failure covers the list.
            _ = try await screen.element(.any(containing: detail))
            try await screen.settledTap(.button("OK"))
        }
        let harbor = try await screen.element(Self.first)
        let floor = try await screen.element(Self.second)
        if refusal == nil {
            XCTAssertLessThan(floor.frame.minY, harbor.frame.minY, "after the write returns")
        }
        else {
            XCTAssertLessThan(harbor.frame.minY, floor.frame.minY, "after the write fails")
        }
    }
}
