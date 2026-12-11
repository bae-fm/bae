import BaeKit

/// The tracks a drag of several picked tracks carries, in no order, and the
/// list they were picked in, whose order core puts them in where it takes
/// them.
public struct DraggedTracks: Equatable {
    public let list: BridgeTrackList
    public let trackIds: [String]

    public init(
        list: BridgeTrackList,
        trackIds: [String]
    ) {
        self.list = list
        self.trackIds = trackIds
    }
}

/// Encoding for the track ids a track row carries in a drag of several picked
/// tracks: a marker line, a line naming the list they were picked in, then the
/// tracks, one per line, in no order. SwiftUI's `.draggable` yields one
/// `String` per view, so the lines join with a newline — track ids are UUIDs,
/// so a newline never occurs inside one — and the marker tells a drag of
/// several tracks from a dragged track's id or an album drag.
public enum TrackDragPayload {
    private static let marker = "bae-tracks"

    /// What a row drags: the track's id alone, or, when it is among several
    /// picked tracks, all of `targets`, picked in `list`.
    public static func encode(_ targets: [String], from list: BridgeTrackList)
        -> String
    {
        precondition(!targets.isEmpty, "a drag carries at least one track")
        guard targets.count > 1 else { return targets[0] }
        return ([marker, list.line] + targets).joined(separator: "\n")
    }

    /// The tracks `payload` carries, or nil for a string no drag of several
    /// tracks made. A string that carries the marker and is not a whole drag
    /// of several tracks throws.
    public static func tracks(in payload: String) throws -> DraggedTracks? {
        let lines =
            payload.split(separator: "\n", omittingEmptySubsequences: true)
            .map(String.init)
        guard lines.first == marker else { return nil }
        guard lines.count > 2, let list = BridgeTrackList(line: lines[1]) else {
            throw MalformedTrackDrag()
        }
        return DraggedTracks(list: list, trackIds: Array(lines.dropFirst(2)))
    }
}

/// A string that carries a drag of several tracks' marker and no list and
/// tracks after it.
struct MalformedTrackDrag: Error {}
