import BaeKit
import FakeCore
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// The playlist receives a drop below the second entry. Core moves the first
/// entry and the page shows the new order within its SwiftUI work budget.
///
/// Spec, §5.3 *Playlists*: the owner moves an entry by a long press and a
/// drag.
final class PlaylistEntryDragMovesItTests: HostedTestCase {
    @MainActor
    func testThePageListsTheEntryBelowTheOther() async throws {
        let state = FakePlaylistState.household()
        let playlist = FakePlaylistState.nightDriveId
        let entries = try XCTUnwrap(state.playlists.first { $0.id == playlist }).entries
        let library = FakeLibrary(playlists: state)
        let screen = try await HostedScreen.playlistPage(
            playlist,
            over: library,
            for: self
        )
        let first = HostedQuery.button(starting: "Harbor Lights")
        let second = HostedQuery.button(starting: "Second Floor")
        let top = try XCTUnwrap(screen.find(first))
        let below = try XCTUnwrap(screen.find(second))
        let before = top.frame.minY
        XCTAssertLessThan(before, below.frame.minY)
        let over = try await screen.performing(
            .moveEntryByDrag,
            settling: "the playlist to show the reordered entries"
        ) {
            try screen.moveRow(top, to: below)
        }
        let place = BridgeEntryPlace.beside(place: .after(positionId: entries[1].positionId))
        XCTAssertEqual(
            library.calls(startingWith: "movePlaylistEntry"),
            [
                RecordedCall(
                    "movePlaylistEntry",
                    "\(playlist), \(entries[0].positionId), \(place)"
                )
            ]
        )
        let moved = try XCTUnwrap(screen.find(first)).frame.minY
        let other = try XCTUnwrap(screen.find(second)).frame.minY
        XCTAssertEqual(other, before, "the entry below took the lifted entry's place")
        XCTAssertGreaterThan(moved, other)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    /// A drop counts the rows the list drew, and the dropped entry stays where
    /// the person put it when the playlist changes before the move's write.
    @MainActor
    func testADroppedEntryStaysInPlaceWhileThePlaylistChanges() throws {
        let playlist = try XCTUnwrap(
            FakePlaylistState.household().playlists
                .first { $0.id == FakePlaylistState.nightDriveId }
        )
        let stored = playlist.entries.enumerated()
            .map { index, entry in
                BridgePlaylistEntryRow(
                    positionId: entry.positionId,
                    track: entry.track,
                    number: UInt64(index + 1),
                    canMoveUp: index > 0,
                    canMoveDown: index < playlist.entries.count - 1
                )
            }
        let drawn = Array(stored.dropFirst())
        let list = PlaylistEntryList()
        // The playlist gains its first entry after the list drew the rest.
        list.receive(.read(stored))
        let move = try XCTUnwrap(list.drop(in: drawn, from: IndexSet(integer: 0), to: 2))
        XCTAssertEqual(move.entry, drawn[0].positionId)
        list.receive(.read(stored))
        var expected = stored.map(\.positionId)
        expected.swapAt(1, 2)
        XCTAssertEqual(list.visibleRows.map(\.positionId), expected)
    }
}
