import BaeKit
import Testing

@testable import bae

@Suite("TrackDragPayload")
struct TrackDragPayloadTests {
    private static let lists: [BridgeTrackList] = [
        .release,
        .playlist(playlistId: "playlist-a"),
        .upNext,
        .upcoming,
        .history(person: nil),
        .history(person: "member-a"),
        .search(query: "two words\nand a line"),
        .work(workId: "work-a"),
        .composerCredits(artistId: "artist-a"),
    ]

    @Test("several picked tracks and their list round-trip", arguments: lists)
    func picksAndListRoundTrip(list: BridgeTrackList) {
        let payload = TrackDragPayload.encode(
            ["track-b", "track-a"],
            from: list
        )

        #expect(
            TrackDragPayload.tracks(in: payload)
                == DraggedTracks(list: list, trackIds: ["track-b", "track-a"])
        )
    }

    @Test("a dragged track alone is its id, which is no drag of several tracks")
    func oneTrackIsItsId() {
        let payload = TrackDragPayload.encode(["track-a"], from: .upNext)

        #expect(payload == "track-a")
        #expect(TrackDragPayload.tracks(in: payload) == nil)
    }

    @Test("a line no list made names no list")
    func aLineNoListMadeNamesNoList() {
        #expect(BridgeTrackList(line: "playlist") == nil)
        #expect(BridgeTrackList(line: "release x") == nil)
        #expect(BridgeTrackList(line: "work !!") == nil)
        #expect(BridgeTrackList(line: "nowhere") == nil)
    }
}
