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
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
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
        let playlist = FakePlaylistState.nightDriveId
        let place = BridgeEntryPlace.beside(
            place: .after(positionId: "\(playlist)-\(FakePlaylistState.secondFloor.trackId)")
        )
        XCTAssertEqual(
            library.calls(startingWith: "movePlaylistEntry"),
            [
                RecordedCall(
                    "movePlaylistEntry",
                    "\(playlist), \(playlist)-\(FakePlaylistState.harborLights.trackId), \(place)"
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
