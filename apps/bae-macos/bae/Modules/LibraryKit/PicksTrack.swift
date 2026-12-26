import AppKit
import BaeKit
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("PickedTracks")

extension UiStore {
    /// The click that taps the row of a track, whose modifiers and count are
    /// its own, not the keyboard's as the gesture ends. A tap with no current
    /// event is a bug: this reports it, tells the person something went wrong
    /// and returns nil.
    @MainActor
    public func click(
        tappingRowOf trackId: String,
        reportingTo bugReports: BugReports
    ) -> NSEvent? {
        guard let click = NSApp.currentEvent else {
            showError(
                logger.reportBug(
                    operation: "pick a track",
                    detail: AppBug(
                        "a tap on a track's row has no current event",
                        localDetail: "the track \(trackId)"
                    ),
                    to: bugReports
                )
            )
            return nil
        }
        return click
    }
}

extension View {
    /// Lets the person pick this row's track together with the other tracks
    /// of `list`, and drag it, or every picked track, out of the list.
    /// Cmd-click picks or unpicks the row, shift-click picks the rows from the
    /// last pick to this one as core reads them from `list`, and a plain click
    /// clears the picks. A drag carries the picked tracks and the list, whose
    /// order core puts them in where it takes them. `drags` is false in a
    /// list whose rows move by dragging them.
    public func picksTrack(
        _ trackId: String,
        in list: BridgeTrackList,
        drags: Bool = true
    ) -> some View {
        modifier(PicksTrack(trackId: trackId, list: list, drags: drags))
    }

    /// Clears the picks of the list this view draws when it appears and when
    /// it goes, so a pick never outlives its list.
    public func clearsPicksWhenShown() -> some View {
        modifier(ClearsPicksWhenShown())
    }
}

private struct PicksTrack: ViewModifier {
    let trackId: String
    let list: BridgeTrackList
    let drags: Bool

    @Environment(\.listedTrackActions)
    private var actions

    func body(content: Content) -> some View {
        let actions = actions
        let list = list
        let trackId = trackId
        content
            .simultaneousGesture(
                TapGesture()
                    .onEnded {
                        guard let modifiers = actions.clickModifiers(trackId)
                        else { return }
                        if modifiers.contains(.command) {
                            actions.picks.toggle(trackId)
                        }
                        else if modifiers.contains(.shift) {
                            actions.extendPicks(list, trackId)
                        }
                        else {
                            actions.picks.clear()
                        }
                    }
            )
            .modifier(
                DragsTracks(
                    enabled: drags,
                    payload: {
                        TrackDragPayload.encode(
                            actions.picks.targets(for: trackId),
                            from: list
                        )
                    }
                )
            )
    }
}

/// Makes a row draggable with `payload`, read when the drag starts.
private struct DragsTracks: ViewModifier {
    let enabled: Bool
    let payload: () -> String

    @ViewBuilder
    func body(content: Content) -> some View {
        if enabled {
            content.draggable(payload())
        }
        else {
            content
        }
    }
}

private struct ClearsPicksWhenShown: ViewModifier {
    @Environment(\.listedTrackActions)
    private var actions

    func body(content: Content) -> some View {
        let picks = actions.picks
        content
            .onAppear { picks.clear() }
            .onDisappear { picks.clear() }
    }
}
