import AppKit
import BaeKit

extension QueuePayload {
    /// The text a row's drag carries, which `init?(reading:reportBug:)` reads.
    static func rowText(
        lane: BridgeQueueLane,
        entryId: String,
        trackId: String
    ) -> String {
        [lane == .manual ? "manual" : "context", entryId, trackId]
            .joined(separator: "\n")
    }

    /// Reads what a drag carries: a row of the queue's own lanes, or text that
    /// names tracks. A row's drag that does not parse is a bug: `reportBug`
    /// gets its detail, and the drag carries nothing.
    init?(reading pasteboard: NSPasteboard, reportBug: (AppBug) -> Void) {
        if let text = pasteboard.string(forType: .queueEntry) {
            let parts = text.components(separatedBy: "\n")
            guard parts.count == 3 else {
                reportBug(
                    AppBug(
                        "a queue row's drag carries the wrong number of fields",
                        localDetail: "\(parts.count) fields"
                    )
                )
                return nil
            }
            let lane: BridgeQueueLane
            switch parts[0] {
            case "manual": lane = .manual
            case "context": lane = .context
            default:
                reportBug(
                    AppBug(
                        "a queue row's drag names an unknown lane",
                        localDetail: "the lane \(parts[0])"
                    )
                )
                return nil
            }
            self = .entry(lane: lane, entryId: parts[1], trackId: parts[2])
            return
        }
        guard (pasteboard.types ?? []).contains(.string) else { return nil }
        self = .tracks
    }
}
