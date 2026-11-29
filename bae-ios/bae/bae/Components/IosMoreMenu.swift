import BaeKit
import SwiftUI

/// The ellipsis button in the accent that opens a menu of its screen's or
/// row's actions (`menu`), as the system draws a pull-down menu, named More
/// to VoiceOver.
struct IosMoreMenu<Menu: View>: View {
    private let menu: Menu

    init(@ViewBuilder menu: () -> Menu) {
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
        .accessibilityLabel(Text("More"))
    }
}
