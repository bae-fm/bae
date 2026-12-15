import BaeKit
import Testing

@testable import MacServices

@Suite("TrackDragPayload")
struct TrackDragPayloadTests {
    private static let lists: [BridgeTrackList] = [
        .release,
        .playlist(playlistId: "playlist-a"),
        .upNext,
        .upcoming,
        .history(member: nil),
        .history(member: "member-a"),
        .search(query: "two words\nand a line"),
        .work(workId: "work-a"),
        .composerCredits(personId: "artist-a"),
    ]

    @Test("several picked tracks and their list round-trip", arguments: lists)
    func picksAndListRoundTrip(list: BridgeTrackList) throws {
        let payload = TrackDragPayload.encode(
            ["track-b", "track-a"],
            from: list
        )

        #expect(
            try TrackDragPayload.tracks(in: payload)
                == DraggedTracks(list: list, trackIds: ["track-b", "track-a"])
        )
    }

    @Test("a dragged track alone is its id, which is no drag of several tracks")
    func oneTrackIsItsId() throws {
        let payload = TrackDragPayload.encode(["track-a"], from: .upNext)

        #expect(payload == "track-a")
        #expect(try TrackDragPayload.tracks(in: payload) == nil)
    }

    @Test("a drag that carries the marker and no list or tracks throws")
    func aBrokenDragThrows() {
        #expect(throws: MalformedTrackDrag.self) {
            try TrackDragPayload.tracks(in: "bae-tracks\nnowhere\ntrack-a")
        }
        #expect(throws: MalformedTrackDrag.self) {
            try TrackDragPayload.tracks(in: "bae-tracks\nrelease")
        }
    }

    @Test("a line no list made names no list")
    func aLineNoListMadeNamesNoList() {
        #expect(BridgeTrackList(line: "playlist") == nil)
        #expect(BridgeTrackList(line: "release x") == nil)
        #expect(BridgeTrackList(line: "work !!") == nil)
        #expect(BridgeTrackList(line: "nowhere") == nil)
    }
}
