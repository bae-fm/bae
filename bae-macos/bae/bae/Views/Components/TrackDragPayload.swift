/// Encoding for the track ids a track row carries in a drag of several picked
/// tracks: a marker line, then the tracks, one per line, in no order, which
/// core orders where it takes them. SwiftUI's `.draggable` yields one `String` per view, so the ids
/// join with a newline — track ids are UUIDs, so a newline never occurs inside
/// one — and the marker tells a drag of several tracks from a dragged track's
/// id or an album drag.
enum TrackDragPayload {
    private static let marker = "bae-tracks"

    /// What a row drags: the track's id alone, or, when it is among several
    /// picked tracks, all of `targets`.
    static func encode(_ targets: [String]) -> String {
        precondition(!targets.isEmpty, "a drag carries at least one track")
        guard targets.count > 1 else { return targets[0] }
        return ([marker] + targets).joined(separator: "\n")
    }

    /// The track ids `payload` carries, or nil for a string no drag of several
    /// tracks made.
    static func tracks(in payload: String) -> [String]? {
        let lines =
            payload.split(separator: "\n", omittingEmptySubsequences: true)
            .map(String.init)
        guard lines.first == marker else { return nil }
        return Array(lines.dropFirst())
    }
}
