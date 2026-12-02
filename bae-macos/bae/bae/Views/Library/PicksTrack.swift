import AppKit
import BaeKit
import SwiftUI

extension View {
    /// Lets the person pick this row's track together with the other tracks
    /// of its list, and drag it, or every picked track, out of the list.
    /// Cmd-click picks or unpicks the row, shift-click picks the rows from the
    /// last pick to this one, and a plain click clears the picks. `order`
    /// gives the ids of the list's rows in the order it shows them, as far
    /// as the list holds them, which a shift-click's range follows. A drag
    /// carries the picked tracks, which core orders where it takes them.
    /// `drags` is false in a list whose rows move by dragging them.
    func picksTrack(
        _ trackId: String,
        among order: @escaping () -> [String],
        drags: Bool = true
    ) -> some View {
        modifier(PicksTrack(trackId: trackId, order: order, drags: drags))
    }

    /// Clears the picks of the list this view draws when it appears and when
    /// it goes, so a pick never outlives its list.
    func clearsPicksWhenShown() -> some View {
        modifier(ClearsPicksWhenShown())
    }
}

private struct PicksTrack: ViewModifier {
    let trackId: String
    let order: () -> [String]
    let drags: Bool

    @Environment(\.listedTrackActions)
    private var actions

    func body(content: Content) -> some View {
        let picks = actions.picks
        let order = order
        let trackId = trackId
        content
            .simultaneousGesture(
                TapGesture()
                    .onEnded {
                        let modifiers = NSEvent.modifierFlags
                        if modifiers.contains(.command) {
                            picks.set(trackId, picked: !picks.contains(trackId))
                        }
                        else if modifiers.contains(.shift) {
                            picks.extend(to: trackId, in: order())
                        }
                        else {
                            picks.clear()
                        }
                    }
            )
            .modifier(
                DragsTracks(
                    enabled: drags,
                    payload: {
                        TrackDragPayload.encode(picks.targets(for: trackId))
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
