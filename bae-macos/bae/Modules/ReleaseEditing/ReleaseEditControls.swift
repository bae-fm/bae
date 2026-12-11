import BaeKit
import BaeKitViews
import SwiftUI

/// The identify bar's trailing controls in a library release's editor: the
/// line of a save that reads audio files first, while it reads them, Cancel
/// while something changed, which keeps its place while hidden, and Save.
struct ReleaseEditControls: View {
    @CountsBody(ReleaseEditControls.self)
    private var countsBody

    let changed: Bool
    let isBusy: Bool
    /// What a save reads before it writes, while it reads it.
    let reading: String?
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
            MacButton("Cancel", action: onCancel)
                .opacity(changed ? 1 : 0)
                .allowsHitTesting(changed)
                .disabled(isBusy)
            MacButton("Save", kind: .primary, action: onSave)
                .keyboardShortcut(.defaultAction)
                .disabled(isBusy)
        }
        .countsLayout(countsBody)
    }
}
