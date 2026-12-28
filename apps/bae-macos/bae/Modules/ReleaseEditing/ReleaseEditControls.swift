import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The identify bar's trailing controls in a library release's editor: what a
/// save that measures audio shows while it runs, Cancel, and Save.
struct ReleaseEditControls: View {
    @CountsBody(ReleaseEditControls.self)
    private var countsBody

    let changed: Bool
    let isBusy: Bool
    /// The share of its audio the running save has measured, while it
    /// measures audio; `nil` while no such save runs.
    let measuring: LatestSource<Double>?
    /// What that save reads before it writes, when it reads a file.
    let reading: String?
    let onCancel: () -> Void
    let onSave: () -> Void

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            if let measuring {
                HStack(spacing: ThemeSpace.related) {
                    // The arc turns until the save has read its sheets and
                    // starts measuring.
                    MacProgressRing(
                        .followed(measuring, turnsWithoutShare: true)
                    )
                    .accessibilityElement()
                    .accessibilityAddTraits(.updatesFrequently)
                    .accessibilityLabel(
                        reading.map { Text(verbatim: $0) } ?? Text("Saving")
                    )
                    if let reading {
                        Text(verbatim: reading)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
                // The board leaves a group space after the line, which
                // the row's related space already holds 8 pt of.
                .padding(.trailing, ThemeSpace.inline)
            }
            MacButton("Cancel", action: onCancel)
                .disabled(!changed || isBusy)
            MacButton("Save", kind: .primary, action: onSave)
                .keyboardShortcut(.defaultAction)
                .disabled(isBusy)
        }
        .countsLayout(countsBody)
    }
}
