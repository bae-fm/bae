import FakeCore
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents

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
        try await screen.wait(for: "the rows to be placed one under another") {
            guard let top = screen.find(first), let below = screen.find(second) else {
                return false
            }
            return top.frame.minY < below.frame.minY
        }
        let before = try await screen.element(first).frame.minY
        let drop = try screen.listDropAction()
        let over = try await screen.performing(
            .moveEntryByDrag,
            settling: "the drop to reach core",
            until: { library.calls(startingWith: "movePlaylistEntry").count == 1 }
        ) {
            drop(IndexSet(integer: 0), 2)
        }
        let moved = try await screen.element(first).frame.minY
        let other = try await screen.element(second).frame.minY
        XCTAssertEqual(other, before, "the entry below took the lifted entry's place")
        XCTAssertGreaterThan(moved, other)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
