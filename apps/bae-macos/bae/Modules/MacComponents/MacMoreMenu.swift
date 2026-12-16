import BaeKit
import BaeKitViews
import SwiftUI

/// The ⋯ button for a push-button row or the corner of a cover.
public struct MacMoreMenu<Items: MacMenuPart>: View {
    @CountsBody(MacMoreMenu.self)
    private var countsBody

    public enum Look {
        case plain
        case boxed
        case overlay
    }

    private let look: Look
    private let label: Text?
    private let isOpen: Binding<Bool>?
    private let items: Items

    public init(items: Items) {
        self.init(look: .plain, label: nil, isOpen: nil, items: items)
    }

    private init(look: Look, label: Text?, isOpen: Binding<Bool>?, items: Items)
    {
        self.look = look
        self.label = label
        self.isOpen = isOpen
        self.items = items
    }

    public var body: some View {
        face
            .fixedSize()
            .accessibilityLabel(label ?? Text("More"))
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var face: some View {
        switch look {
        case .plain:
            MacIconButton.menu(
                symbol: "ellipsis",
                label: "More",
                iconSize: .medium,
                items: { items.entries }
            )
        case .boxed:
            MacButton(
                kind: .plain,
                menu: { items.entries },
                label: {
                    BoxedIconFace(size: .control, isPressed: false) { glyph }
                }
            )
        case .overlay:
            MacButton(
                kind: .plain,
                isOpen: isOpen,
                menu: { items.entries },
                label: { glyph.modifier(MoreMenuCoverFace()) }
            )
        }
    }

    private var glyph: some View {
        Image(systemName: "ellipsis").themeIcon(.medium)
    }
}

// Equatable menu parts use the initializer for the plain button. The boxed
// and cover initializers take a closure, so those menus don't use this comparison.
extension MacMoreMenu: Equatable where Items: Equatable {
    nonisolated public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.items == rhs.items
    }
}

public struct MacMoreMenuItems: MacMenuPart {
    fileprivate let build: () -> [MacMenuEntry]
    public var entries: [MacMenuEntry] { build() }
}

extension MacMoreMenu where Items == MacMoreMenuItems {
    public init(
        look: Look = .plain,
        label: Text? = nil,
        isOpen: Binding<Bool>? = nil,
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) {
        self.init(
            look: look,
            label: label,
            isOpen: isOpen,
            items: MacMoreMenuItems(build: items)
        )
    }
}

/// The fill over a cover turns to the accent under the pointer.
private struct MoreMenuCoverFace: ViewModifier {
    @Environment(\.accentChoice)
    private var accent
    @State
    private var isHovered = false

    func body(content: Content) -> some View {
        content
            .foregroundStyle(
                isHovered ? accent.onAccentFillColor : Theme.onFill
            )
            .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
            .background(isHovered ? accent.fillColor : Theme.scrim)
            .clipShape(Circle())
            .onHover { isHovered = $0 }
    }
}
