import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// What the pressing is made of: each carrier by name with its count shown
/// and stepped, a control removing it, and a menu adding one more carrier.
struct MediaCountsEditor: View {
    @CountsBody(MediaCountsEditor.self)
    private var countsBody

    let media: [BridgeMediaCount]
    /// The pressing names no medium, as core says, so the control that adds
    /// one stands alone.
    let isEmpty: Bool
    /// The media the pressing does not hold yet, as core offers them.
    let offered: [BridgeMedium]
    let write: @MainActor (BridgePressingFactEdit) async -> Void
    /// The editor takes no input, as while the release editor reads a file.
    var off = false

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            ForEach(media, id: \.medium) { counted in
                MediumCountRow(
                    counted: counted,
                    setCount: { commit(counted.medium, count: $0) },
                    remove: { commit(counted.medium, count: 0) },
                    off: off
                )
            }
            MacButton(
                kind: .plain,
                menu: {
                    for medium in offered {
                        MacMenuItem(
                            verbatim: bridgeMediumLabel(medium: medium).text
                        ) {
                            commit(medium, count: 1)
                        }
                    }
                }
            ) {
                AddEntryLabel(
                    words: isEmpty
                        ? String(localized: "Add medium")
                        : String(localized: "Add")
                )
            }
            .fixedSize()
            .accessibilityLabel(String(localized: "Add medium"))
        }
        .countsLayout(countsBody)
    }

    /// Sends the one medium's new count, with zero removing it, for core to
    /// apply to the media it holds.
    private func commit(_ medium: BridgeMedium, count: UInt32) {
        Task {
            await write(
                .mediumCount(
                    mediaCount: BridgeMediaCount(medium: medium, count: count)
                )
            )
        }
    }
}

/// One carrier of the pressing: its name, its count with a stepper, and its
/// own remove button, since nobody looks for removal at a count of zero.
private struct MediumCountRow: View {
    @CountsBody(MediumCountRow.self)
    private var countsBody

    let counted: BridgeMediaCount
    let setCount: (UInt32) -> Void
    let remove: () -> Void
    let off: Bool

    private var name: String {
        bridgeMediumLabel(medium: counted.medium).text
    }

    var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            Text(name)
            Text("\u{00D7}\(Int(counted.count))")
                .monospacedDigit()
                .foregroundStyle(Theme.textSecondary)
            MacStepper(
                label: String(localized: "Number of \(name)"),
                value: Binding(
                    get: { Int(counted.count) },
                    set: { setCount(UInt32($0)) }
                ),
                off: off
            )
            MacIconButton.remove(name, action: remove)
        }
        .themeText(.body)
        .fixedSize()
        .countsLayout(countsBody)
    }
}
