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
    /// The caller's controls at the far end, built once as the caller makes
    /// the bar, so that the bar can compare them.
    let trailing: Trailing

    init(
        spacing: CGFloat,
        identifyEnabled: @escaping @MainActor () -> Bool,
        onAutomatic: @escaping () -> Void,
        onSearch: @escaping () -> Void,
        onMetadataCommand: @escaping (ReleaseMetadataCommand) -> Void,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.spacing = spacing
        self.identifyEnabled = identifyEnabled
        self.onAutomatic = onAutomatic
        self.onSearch = onSearch
        self.onMetadataCommand = onMetadataCommand
        self.trailing = trailing()
    }

    var body: some View {
        // The trailing controls wrap onto a second line, at the right, when
        // the pane has no room for them beside the identify group.
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .center, spacing: spacing) {
                identifyGroup
                Spacer(minLength: ThemeSpace.group)
                trailing
            }
            VStack(alignment: .trailing, spacing: ThemeSpace.related) {
                identifyGroup
                    .frame(maxWidth: .infinity, alignment: .leading)
                trailing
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

/// Two bars are equal when they show the same: the same spacing, whether the
/// identify controls take input, and equal trailing controls. The identify
/// actions name the release alone, so they stay out of the comparison.
extension MacIdentifyBar: @MainActor Equatable where Trailing: Equatable {
    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.spacing == rhs.spacing
            && lhs.identifyEnabled() == rhs.identifyEnabled()
            && lhs.trailing == rhs.trailing
    }
}
