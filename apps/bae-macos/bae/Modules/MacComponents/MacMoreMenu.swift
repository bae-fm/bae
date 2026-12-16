import BaeKit
import BaeKitViews
import SwiftUI

/// The ⋯ button for a push-button row or the corner of a cover.
@MainActor
public enum MacMoreMenu {
    /// Draws the dots on the boxed icon's face beside a page's Play.
    public static func boxed(
        label: Text = Text("More"),
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) -> some View {
        MacButton(kind: .plain, menu: items) {
            BoxedIconFace(size: .control, isPressed: false) {
                Image(systemName: "ellipsis")
                    .themeIcon(.medium)
            }
        }
        .fixedSize()
        .accessibilityLabel(label)
    }

    /// Draws the dots on a round fill over a cover.
    public static func overCover(
        label: Text = Text("More"),
        isOpen: Binding<Bool>? = nil,
        @MacMenuBuilder items: @escaping () -> [MacMenuEntry]
    ) -> some View {
        MacButton(kind: .plain, isOpen: isOpen, menu: items) {
            Image(systemName: "ellipsis")
                .themeIcon(.medium)
                .modifier(MoreMenuCoverFace())
        }
        .fixedSize()
        .accessibilityLabel(label)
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
