import BaeKit
import BaeKitViews
import SwiftUI

/// A glyph button with its label for VoiceOver and its help for the pointer.
public struct MacIconButton: View {
    @CountsBody(MacIconButton.self)
    private var countsBody

    public enum Look {
        case hover(active: Bool, faint: Bool, hitSize: CGFloat)
        /// The hover look, for a button that takes drops: while something
        /// is dragged over it, it grows on a strong accent fill.
        case dropTarget(active: Bool, targeted: Bool)
        case boxed(small: Bool)
        case borderless
        /// A Remove glyph at the end of a row, with space on either side.
        case rowRemove

        fileprivate var horizontalPadding: CGFloat {
            if case .rowRemove = self {
                ThemeSpace.inline
            }
            else {
                0
            }
        }
    }

    /// What pressing the button does.
    enum Press {
        case action(role: ButtonRole?, () -> Void)
        /// Opens bae's menu of the entries under the button.
        case menu(() -> [MacMenuEntry], isOpen: Binding<Bool>?)
    }

    let symbol: String
    let label: LocalizedStringKey
    let help: LocalizedStringKey?
    let iconSize: ThemeIcon
    let look: Look
    let press: Press

    public init(
        symbol: String,
        label: LocalizedStringKey,
        help: LocalizedStringKey? = nil,
        active: Bool = false,
        faint: Bool = false,
        iconSize: ThemeIcon = .large,
        hitSize: CGFloat = ThemeSize.hitTarget,
        role: ButtonRole? = nil,
        action: @escaping () -> Void
    ) {
        self.init(
            symbol: symbol,
            label: label,
            help: help,
            iconSize: iconSize,
            look: .hover(active: active, faint: faint, hitSize: hitSize),
            role: role,
            action: action
        )
    }

    public init(
        symbol: String,
        label: LocalizedStringKey,
        help: LocalizedStringKey? = nil,
        iconSize: ThemeIcon,
        look: Look,
        role: ButtonRole? = nil,
        action: @escaping () -> Void
    ) {
        self.init(
            symbol: symbol,
            label: label,
            help: help,
            iconSize: iconSize,
            look: look,
            press: .action(role: role, action)
        )
    }

    private init(
        symbol: String,
        label: LocalizedStringKey,
        help: LocalizedStringKey?,
        iconSize: ThemeIcon,
        look: Look,
        press: Press
    ) {
        self.symbol = symbol
        self.label = label
        self.help = help
        self.iconSize = iconSize
        self.look = look
        self.press = press
    }

    /// A button that opens a menu: the glyph in secondary text, as the
    /// resting icon button draws it.
    static func menu(
        symbol: String,
        label: LocalizedStringKey,
        help: LocalizedStringKey? = nil,
        iconSize: ThemeIcon = .large,
        isOpen: Binding<Bool>? = nil,
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) -> Self {
        Self(
            symbol: symbol,
            label: label,
            help: help,
            iconSize: iconSize,
            look: .hover(
                active: false,
                faint: false,
                hitSize: ThemeSize.hitTarget
            ),
            press: .menu(items, isOpen: isOpen)
        )
    }

    public static func more(
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) -> some View {
        menu(symbol: "ellipsis", label: "More", iconSize: .medium, items: items)
            .fixedSize()
    }

    public static func remove(
        _ name: String,
        inRow: Bool = false,
        action: @escaping () -> Void
    ) -> Self {
        Self(
            symbol: inRow ? "xmark" : "xmark.circle.fill",
            label: "Remove \(name)",
            iconSize: inRow ? .badge : .medium,
            look: inRow
                ? .rowRemove
                : .hover(
                    active: false,
                    faint: true,
                    hitSize: BoxedIconButtonStyle.Size.small.side
                ),
            role: .destructive,
            action: action
        )
    }

    public var body: some View {
        Group {
            switch press {
            case .action(let role, let action):
                actionButton(role: role, action: action)
            case .menu(let items, let isOpen):
                MacButton(kind: .plain, isOpen: isOpen, menu: items) {
                    glyph.foregroundStyle(Theme.textSecondary)
                }
                .help(help ?? label)
                .accessibilityLabel(label)
            }
        }
        .countsLayout(countsBody)
    }

    private var glyph: some View {
        Image(systemName: symbol)
            .themeIcon(iconSize)
            .frame(width: hitSize, height: hitSize)
            .padding(.horizontal, look.horizontalPadding)
            .contentShape(Rectangle())
    }

    private func actionButton(
        role: ButtonRole?,
        action: @escaping () -> Void
    ) -> some View {
        let button = Button(role: role, action: action) {
            glyph
        }
        return Group {
            switch look {
            case .hover(let active, let faint, _):
                button.buttonStyle(
                    IconHoverButtonStyle(isOn: active, faint: faint)
                        .accentFocus()
                )
            case .dropTarget(let active, let targeted):
                button
                    .buttonStyle(
                        IconHoverButtonStyle(isOn: active, faint: false)
                            .accentFocus()
                    )
                    .background(
                        DropTargetFill(
                            targeted: targeted,
                            cornerRadius: ThemeRadius.control
                        )
                    )
            case .boxed(let small):
                button.buttonStyle(
                    BoxedIconButtonStyle(size: small ? .small : .control)
                        .focused
                )
            case .borderless, .rowRemove:
                button
                    .foregroundStyle(Theme.textSecondary)
                    .buttonStyle(.accentBorderless)
            }
        }
        .help(help ?? label)
        .accessibilityLabel(label)
    }

    private var hitSize: CGFloat? {
        switch look {
        case .hover(_, _, let hitSize): hitSize
        case .dropTarget: ThemeSize.hitTarget
        case .boxed, .borderless, .rowRemove: nil
        }
    }
}
