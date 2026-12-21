import BaeKit
import BaeKitViews
import SwiftUI

/// A pull-down button in a bar, as iOS draws one: the choice it shows and a
/// chevron after it, in the accent. It opens the system's menu of the
/// choices (`menu`). `tinted` draws it among words as a pop-up button: a
/// capsule on the accent's tint in the detail size, with the up-down chevron
/// of a choice its menu changes.
public struct IosPullDownButton<Menu: View>: View {
    @CountsBody(IosPullDownButton.self)
    private var countsBody

    private let choice: Text
    private let tinted: Bool
    private let menu: Menu

    public init(_ choice: Text, tinted: Bool = false, @ViewBuilder menu: () -> Menu) {
        self.choice = choice
        self.tinted = tinted
        self.menu = menu()
    }

    public var body: some View {
        SwiftUI.Menu {
            menu
        } label: {
            HStack(spacing: ThemeSpace.inline) {
                choice.themeText(tinted ? .detail : .body)
                    .lineLimit(tinted ? nil : 1)
                Image(systemName: tinted ? "chevron.up.chevron.down" : "chevron.down")
                    .themeIcon(.small)
                    .layoutPriority(tinted ? 0 : 1)
                    .accessibilityHidden(true)
            }
            .foregroundStyle(Theme.accent)
            .padding(.horizontal, tinted ? ThemeSpace.group : 0)
            .padding(.vertical, tinted ? ThemeSpace.compact : 0)
            .background(tinted ? Theme.accentSoft : .clear, in: Capsule())
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
        .countsLayout(countsBody)
    }
}
