import BaeKit
import Foundation

/// A queue row. `entryId` is unique across both lanes: every row is an entry
/// of its own, so the same track queued twice is two rows. `track.trackId` is
/// what a cross-lane drag enqueues (a context row dropped into "Up next"
/// inserts the track; entry ids only ever address a row in their own lane).
extension BridgeQueueEntry: Identifiable {
    public var id: String {
        entryId
    }
}

/// The context lane (what the queue is playing from): its kind (a release, a
/// list of tracks or the whole library, which the section header labels).
/// Shown as its own section, distinct from the manual "Up next" lane. Its tracks are
/// read through `PlaybackStore`'s upcoming read, not carried here.
public struct QueuePlaybackContext: Equatable, Sendable {
    public let kind: BridgePlaybackSourceKind
    /// The display title of what the context plays from — the album title when
    /// the source is a single release, `nil` for a multi-release source or the
    /// whole library. The UI appends it to the localized section label.
    public let sourceTitle: String?
    public init(bridge: BridgePlaybackContext) {
        kind = bridge.kind
        sourceTitle = bridge.sourceTitle
    }

    /// The title of the queue section that shows what plays from this source.
    public var heading: String {
        switch kind {
        case .release:
            guard let sourceTitle else {
                return String(
                    localized: "Playing from",
                    table: "Queue",
                    bundle: .baeKit
                )
            }
            return String(
                localized: "Playing from · \(sourceTitle)",
                table: "Queue",
                bundle: .baeKit
            )
        case .tracks:
            return String(
                localized: "These tracks",
                table: "Queue",
                bundle: .baeKit
            )
        case .library:
            return String(
                localized: "Your library",
                table: "Queue",
                bundle: .baeKit
            )
        }
    }
}
