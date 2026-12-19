import BaeKit
import BaeKitViews
import SwiftUI

/// The bar of identify entries: the Identify label, Automatic and Search,
/// the Metadata menu where the caller offers its commands, and the caller's
/// own trailing controls at the far end.
struct MacIdentifyBar<Trailing: View>: View {
    @CountsBody(MacIdentifyBar.self)
    private var countsBody

    /// The space between the identify group and the trailing controls.
    let spacing: CGFloat
    /// Whether the identify controls take input, which a read or save in
    /// flight stops. The controls' modifier calls it in its own body.
    let identifyEnabled: @MainActor () -> Bool
    let onAutomatic: () -> Void
    let onSearch: () -> Void
    /// Runs the command the Metadata menu picks.
    let onMetadataCommand: (ReleaseMetadataCommand) -> Void
    @ViewBuilder
    let trailing: () -> Trailing

    var body: some View {
        // The trailing controls wrap onto a second line, at the right, when
        // the pane has no room for them beside the identify group.
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .center, spacing: spacing) {
                identifyGroup
                Spacer(minLength: ThemeSpace.group)
                trailing()
            }
            VStack(alignment: .trailing, spacing: ThemeSpace.related) {
                identifyGroup
                    .frame(maxWidth: .infinity, alignment: .leading)
                trailing()
            }
        }
        .countsLayout(countsBody)
    }

    private var identifyGroup: some View {
        HStack(spacing: ThemeSpace.related) {
            Text("Identify")
                .themeText(.strong)
                .foregroundStyle(Theme.textSecondary)
                // The label is centred on the buttons, 4 pt lower than their
                // tops, which would read it after them.
                .accessibilitySortPriority(1)
            MacButton("Automatic") { onAutomatic() }
            MacButton("Search") { onSearch() }
            metadataMenu(onMetadataCommand)
        }
        // One group, read whole before the trailing controls.
        .accessibilityElement(children: .contain)
        .accessibilitySortPriority(1)
        .enabled(while: identifyEnabled)
    }

    /// Commands that replace the draft's metadata.
    private func metadataMenu(
        _ run: @escaping (ReleaseMetadataCommand) -> Void
    ) -> some View {
        MacButton(
            kind: .secondary,
            menu: {
                for command in ReleaseMetadataCommand.allCases {
                    MacMenuItem(verbatim: command.title) {
                        run(command)
                    }
                }
            }
        ) {
            Image(systemName: "ellipsis")
        }
        .accessibilityLabel(Text("Metadata"))
        .fixedSize()
    }
}
