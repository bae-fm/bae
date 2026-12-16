import BaeKit
import BaeKitViews
import SwiftUI

/// The ⋯ button of a row, with the row's actions in its menu: a row offers
/// its actions here, not as a button of each. `overlay` draws the button
/// round on a dark fill, for a place on a cover; `boxed` draws it on the
/// push button's fill, beside a page's Play. `label` names it to screen
/// readers.
public struct MacMoreMenu<Items: MacMenuPart>: View {
    @CountsBody(MacMoreMenu.self)
    private var countsBody

    /// How the button looks.
    public enum Look: Equatable {
        case plain
        case boxed
        case overlay
    }

    let look: Look
    let label: Text
    /// True while the menu is open.
    let isOpen: Binding<Bool>?
    let items: Items

    @Environment(\.accentChoice)
    private var accent
    @State
    private var isHovered = false

    public init(
        look: Look = .plain,
        label: Text = Text("More"),
        items: Items
    ) {
        self.look = look
        self.label = label
        self.isOpen = nil
        self.items = items
    }

    public var body: some View {
        Group {
            switch look {
            case .plain:
                MacIconButton.menu(
                    symbol: "ellipsis",
                    label: "More",
                    iconSize: .medium,
                    isOpen: isOpen,
                    items: { items.entries }
                )
            case .boxed:
                MacButton(kind: .plain, isOpen: isOpen, menu: { items.entries })
                {
                    boxedDots
                }
            case .overlay:
                MacButton(kind: .plain, isOpen: isOpen, menu: { items.entries })
                {
                    overlayDots
                }
            }
        }
        .fixedSize()
        .onHover { isHovered = $0 }
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }

    /// The dots on the push button's boxed face, as the design draws a boxed
    /// icon button.
    private var boxedDots: some View {
        BoxedIconFace(size: .control, isPressed: false) {
            Image(systemName: "ellipsis")
                .themeIcon(.medium)
        }
    }

    /// The dots on a round fill that turns to the accent under the pointer.
    private var overlayDots: some View {
        Image(systemName: "ellipsis")
            .themeIcon(.medium)
            .foregroundStyle(
                isHovered ? accent.onAccentFillColor : Theme.onFill
            )
            .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
            .background(isHovered ? accent.fillColor : Theme.scrim)
            .clipShape(Circle())
    }
}

/// Items a caller builds when the person opens the menu.
public struct MacMoreMenuBuilder: MacMenuPart {
    let build: () -> [MacMenuEntry]

    public var entries: [MacMenuEntry] { build() }
}

extension MacMoreMenu where Items == MacMoreMenuBuilder {
    public init(
        look: Look = .plain,
        label: Text = Text("More"),
        isOpen: Binding<Bool>? = nil,
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) {
        self.look = look
        self.label = label
        self.isOpen = isOpen
        self.items = MacMoreMenuBuilder(build: items)
    }
}

extension MacMoreMenu: Equatable where Items: Equatable {
    nonisolated public static func == (first: Self, second: Self) -> Bool {
        first.look == second.look && first.label == second.label
            && first.items == second.items
    }
}
