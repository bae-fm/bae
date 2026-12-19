import BaeKit
import BaeKitConcurrency
import BaeKitStore
import MacServices
import SwiftUI

/// The row of the track a reveal names, as that row reports itself to the
/// grid that scrolls to it: the row exists only once the album's detail is
/// laid out, which the grid cannot see from its own slots.
struct RevealedTrackRow: Equatable {
    let trackId: String
    let bounds: Anchor<CGRect>
}

struct RevealedTrackRowKey: PreferenceKey {
    static let defaultValue: RevealedTrackRow? = nil

    static func reduce(
        value: inout RevealedTrackRow?,
        nextValue: () -> RevealedTrackRow?
    ) {
        value = value ?? nextValue()
    }
}

/// The reveal the album grid shows. The grid changes it as its reveal starts
/// and ends, and the rows that read its track draw again, where the detail's
/// slot keeps the view it was built with.
@MainActor
@Observable
final class RevealedTrack {
    private(set) var reveal: AlbumReveal?
    @ObservationIgnored
    private var destination: BridgeAlbumPlace?
    @ObservationIgnored
    private let scroll = CancellableTaskSlot()

    /// The track whose row the reveal names, if any.
    var id: String? { reveal?.trackId }

    func begin(_ request: AlbumReveal) {
        waitForPlace()
        reveal = request
    }

    /// The card's place changed. Hold the page at its new place.
    func show(
        at place: BridgeAlbumPlace,
        _ work: @escaping @MainActor () async -> Void
    ) {
        guard destination != place else { return }
        waitForPlace()
        destination = place
        scroll.replace {
            guard !Task.isCancelled else { return }
            await work()
        }
    }

    func waitForPlace() {
        scroll.cancel()
        destination = nil
    }

    /// End the reveal of `albumId`, or of any album when nil. Returns
    /// whether there was one to end.
    func end(of albumId: String?) -> Bool {
        guard let reveal, albumId == nil || reveal.albumId == albumId else {
            return false
        }
        waitForPlace()
        self.reveal = nil
        return true
    }
}

extension EnvironmentValues {
    /// The album grid's revealed track, which the grid sets on the album
    /// detail it lays out; outside a grid, no track.
    @Entry
    var revealedTrack: RevealedTrack?
}

extension EnvironmentValues {
    /// The id of the track the grid's reveal names, which a list builds the
    /// row of whether or not the row is in view; `nil` outside a grid or with
    /// no reveal.
    @MainActor
    public var revealedTrackId: String? { revealedTrack?.id }
}

extension View {
    /// Marks this view as `trackId`'s row, which a reveal naming the track
    /// scrolls into view and then flashes.
    public func revealsAsTrackRow(_ trackId: String) -> some View {
        modifier(RevealsAsTrackRow(trackId: trackId))
    }
}

private struct RevealsAsTrackRow: ViewModifier {
    @Environment(\.revealedTrack)
    private var revealedTrack
    let trackId: String

    func body(content: Content) -> some View {
        let revealed = revealedTrack?.id == trackId
        content.anchorPreference(
            key: RevealedTrackRowKey.self,
            value: .bounds
        ) { bounds in
            revealed
                ? RevealedTrackRow(trackId: trackId, bounds: bounds) : nil
        }
    }
}
