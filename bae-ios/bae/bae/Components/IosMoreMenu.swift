import BaeKit
import SwiftUI

/// The ellipsis button in the accent that opens a menu of its screen's or
/// row's actions (`menu`), as the system draws a pull-down menu, named More
/// to VoiceOver, or `label` where several show at once, such as one on each
/// row of a list, or where the screen names its options, such as Album
/// options.
struct IosMoreMenu<Menu: View>: View {
    private let label: Text
    private let menu: Menu

    init(label: Text = Text("More"), @ViewBuilder menu: () -> Menu) {
        self.label = label
        self.menu = menu()
    }

    var body: some View {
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
    }
}
