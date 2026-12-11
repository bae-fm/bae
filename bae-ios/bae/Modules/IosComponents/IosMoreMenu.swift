import BaeKit
import BaeKitViews
import SwiftUI

/// The ellipsis button in the accent that opens a menu of its screen's or
/// row's actions (`menu`), as the system draws a pull-down menu, named More
/// to VoiceOver, or `label` where several show at once, such as one on each
/// row of a list, or where the screen names its options, such as Album
/// options.
public struct IosMoreMenu<Menu: View>: View {
    @CountsBody(IosMoreMenu.self)
    private var countsBody

    private let label: Text
    private let menu: Menu

    @Environment(\.endsRow)
    private var endsRow

    public init(label: Text = Text("More"), @ViewBuilder menu: () -> Menu) {
        self.label = label
        self.menu = menu()
    }

    public var body: some View {
        SwiftUI.Menu {
            menu
        } label: {
            Image(systemName: "ellipsis")
                .themeIcon(.large)
                .foregroundStyle(Theme.accent)
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        // At the end of a row the button's 44 point box reaches past the
        // row's padding, as the board's does, so the row stays 44 points
        // high and the button ends 6 points from the list's edge.
        .padding(.vertical, endsRow ? -ThemeSpace.fieldInset : 0)
        .padding(.trailing, endsRow ? -ThemeSpace.fieldInset : 0)
        .countsLayout(countsBody)
    }
}

extension EnvironmentValues {
    /// Whether the view is the end control of an `IosRow`, which `IosRow`
    /// sets.
    @Entry
    var endsRow = false
}
