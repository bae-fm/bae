import BaeKit
import FakeCore
import XCTest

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
}
