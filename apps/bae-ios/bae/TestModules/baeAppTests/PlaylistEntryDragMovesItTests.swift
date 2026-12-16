import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person lifts an entry with a long press and drops it below another, in
/// a window of the running app. Core moves the entry, the page lists it in
/// its new place, and every view the window counts does no more SwiftUI work
/// than its budget from the lift until the app has settled.
///
/// Spec, §5.3 *Playlists*: the owner moves an entry by a long press and a
/// drag.
final class PlaylistEntryDragMovesItTests: XCTestCase {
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
        let over = try await screen.counting("moving the entry") {
            try await screen.moveRow(first, to: second)
            try await screen.wait(for: "core to receive the move") {
                !library.calls(startingWith: "movePlaylistEntry").isEmpty
            }
            try await screen.untilSettled()
            return WorkBudgets.overBudget(.moveEntryByDrag, counter: screen.work)
        }
        let moved = try await screen.element(first).frame.minY
        let other = try await screen.element(second).frame.minY
        XCTAssertEqual(other, before, "the entry below took the lifted entry's place")
        XCTAssertGreaterThan(moved, other)
        XCTAssertEqual(library.calls(startingWith: "movePlaylistEntry").count, 1)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
