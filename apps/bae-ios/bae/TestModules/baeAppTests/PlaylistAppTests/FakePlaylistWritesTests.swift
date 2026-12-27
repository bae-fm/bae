import FakeCore
import XCTest

@testable import ShotsHarness

final class FakePlaylistWritesTests: XCTestCase {
    @MainActor
    func testAMovePlacesTheEntryAfterItsTarget() async throws {
        let state = FakePlaylistState.household()
        let id = FakePlaylistState.nightDriveId
        let playlist = try XCTUnwrap(state.playlists.first { $0.id == id })
        let positions = playlist.entries.map(\.positionId)
        let line = OwedAnswers()
        defer { line.close() }
        let fake = FakePlaylists(line: line, state: state)
        let move = Task {
            try await fake.movePlaylistEntry(
                playlist: id,
                position: positions[0],
                place: .beside(place: .after(positionId: positions[1]))
            )
        }
        try await Wait.until { line.calls.all.contains { $0.name == "movePlaylistEntry" } }
        XCTAssertTrue(line.handOnNext())
        try await move.value
        let updated = try XCTUnwrap(state.playlists.first { $0.id == id })
        XCTAssertEqual(
            updated.entries.map(\.positionId),
            [positions[1], positions[0], positions[2]]
        )
    }
}
