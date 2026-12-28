import BaeKit
import BaeKitViews
import SwiftUI

/// The identify bar's trailing controls in a library release's editor: the
/// line of a save that reads audio files first, Cancel, and Save. While the
/// save waits on a busy MusicBrainz, Cancel stops it and keeps the changes.
struct ReleaseEditControls: View {
    @CountsBody(ReleaseEditControls.self)
    private var countsBody

    let changed: Bool
    let isBusy: Bool
    /// What a save reads before it writes, while it reads it.
    let reading: String?
    /// The save that runs waits on a busy MusicBrainz.
    let saveWaits: Bool
    let onStopSave: () -> Void
    let onCancel: () -> Void
    let onSave: () -> Void

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            if let reading {
                MacSpinner(Text(verbatim: reading), size: 14)
                    // The board leaves a group space after the line, which
                    // the row's related space already holds 8 pt of.
                    .padding(.trailing, ThemeSpace.inline)
            }
            MacButton("Cancel", action: saveWaits ? onStopSave : onCancel)
                .disabled(!saveWaits && (!changed || isBusy))
            MacButton("Save", kind: .primary, action: onSave)
                .keyboardShortcut(.defaultAction)
                .disabled(isBusy)
        }
        .countsLayout(countsBody)
    }
}
