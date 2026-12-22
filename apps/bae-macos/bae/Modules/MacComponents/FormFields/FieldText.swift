import AppKit
import BaeKit
import SwiftUI

extension View {
    /// Sets the text of this `TextField` or `SecureField`, `text`, in `role`
    /// and `color`, and draws it as bright while the field is off as while it
    /// is on. The view that contains the field reads whether it is on, and
    /// dims it or changes `color` as its board does.
    public func fieldText(
        _ text: Binding<String>,
        _ role: ThemeText,
        color: Color = Theme.textPrimary,
        secret: Bool = false
    ) -> some View {
        modifier(
            FieldText(text: text, role: role, color: color, secret: secret)
        )
    }
}

/// AppKit draws a disabled field's text at half its opacity, and SwiftUI turns
/// its field off by disabling AppKit's. So the text of a field that is off is
/// clear, and `FieldTextLabel` draws it.
private struct FieldText: ViewModifier {
    /// Read here only while the field is off, so typing runs no body here.
    let text: Binding<String>
    let role: ThemeText
    let color: Color
    let secret: Bool

    @Environment(\.isEnabled)
    private var isEnabled

    func body(content: Content) -> some View {
        content
            .foregroundStyle(isEnabled ? color : .clear)
            .overlay {
                if !isEnabled {
                    FieldTextLabel(
                        text: text.wrappedValue,
                        role: role,
                        color: color,
                        secret: secret
                    )
                    // SwiftUI would disable the label with the field.
                    .environment(\.isEnabled, true)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
                }
            }
            .themeText(role)
    }
}

/// The text of a field as AppKit draws it at rest, dots for a secret, in a
/// label that takes no typing.
private struct FieldTextLabel: NSViewRepresentable {
    let text: String
    let role: ThemeText
    let color: Color
    let secret: Bool

    func makeNSView(context _: Context) -> NSTextField {
        let label = secret ? NSSecureTextField() : NSTextField()
        label.isEditable = false
        label.isSelectable = false
        label.isBordered = false
        label.drawsBackground = false
        label.usesSingleLineMode = true
        label.lineBreakMode = .byClipping
        return label
    }

    func updateNSView(_ label: NSTextField, context _: Context) {
        label.font = role.nsFont
        label.textColor = NSColor(color)
        label.stringValue = text
    }

    /// The field's own size, which the overlay proposes.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: NSTextField,
        context _: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }
}
