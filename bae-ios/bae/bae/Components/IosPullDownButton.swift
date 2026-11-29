import BaeKit
import SwiftUI

/// A pull-down button in a bar, as iOS draws one: the choice it shows and a
/// chevron after it, in the accent. It opens the system's menu of the
/// choices (`menu`).
struct IosPullDownButton<Menu: View>: View {
    private let choice: Text
    private let menu: Menu

    init(_ choice: Text, @ViewBuilder menu: () -> Menu) {
        self.choice = choice
        self.menu = menu()
    }

    var body: some View {
        SwiftUI.Menu {
            menu
        } label: {
            HStack(spacing: ThemeSpace.inline) {
                choice.themeText(.body)
                Image(systemName: "chevron.down")
                    .themeIcon(.small)
                    .accessibilityHidden(true)
            }
            .foregroundStyle(Theme.accent)
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
    }
}
