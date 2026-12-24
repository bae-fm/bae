import BaeKit
import BaeKitViews
import SwiftUI

/// A text field in the shared boxed chrome: the field's height, inset,
/// corners, fill and focus ring are `FieldChrome`'s, and its placeholder is
/// the tertiary colour, which a plain `TextField` on macOS would draw in the
/// system's own. A field under a visible label has no placeholder, since the
/// label names it; its label names it to assistive technology.
/// `invalid` turns its edge red. A field that is off dims as a whole, whatever
/// view turned it off.
/// A field that owns its focus can take the keyboard whenever it is on: as
/// it appears, and again each time it turns back on, since turning a field
/// off takes the keyboard from it and AppKit gives it back to no field.
public struct BoxedField<Focus: Hashable>: View {
    @CountsBody(BoxedField.self)
    private var countsBody

    /// Who owns the field's focus: the field itself, or a caller that moves
    /// the focus between its fields. Either way one value says whether the
    /// field is focused, and the ring draws from it.
    enum FocusOwner {
        /// The field takes the focus whenever it is on when `whenOn`.
        case own(whenOn: Bool)
        /// The field is focused when the caller's `FocusState` holds `value`.
        case shared(FocusState<Focus>.Binding, value: Focus)
    }

    let placeholder: LocalizedStringKey?
    let text: EditedText
    let font: ThemeText
    let secret: Bool
    let invalid: Bool
    let owner: FocusOwner

    public var body: some View {
        Group {
            let box =
                textField.modifier(
                    BoxedFieldFocus(owner: owner, invalid: invalid)
                )
            if let placeholder {
                box.accessibilityLabel(Text(placeholder))
            }
            else {
                box
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var textField: some View {
        field
            .labelsHidden()
            .textFieldStyle(.plain)
            .fieldText(text.binding, font, secret: secret)
    }

    /// The field, titled with an empty String, not a literal, so the title
    /// is not a localizable key: the prompt names it.
    @ViewBuilder
    private var field: some View {
        if secret {
            SecureField(String(), text: text.binding, prompt: prompt)
        }
        else {
            TextField(String(), text: text.binding, prompt: prompt)
        }
    }

    /// The placeholder, which assistive technology reads as the field's
    /// placeholder, in the tertiary colour.
    private var prompt: Text? {
        placeholder.map { Text($0).foregroundColor(Theme.textTertiary) }
    }

    /// A field that owns its focus, and takes the keyboard whenever it is
    /// on when `focusesWhenOn`.
    public init(
        placeholder: LocalizedStringKey? = nil,
        text: Binding<String>,
        font: ThemeText = .body,
        secret: Bool = false,
        invalid: Bool = false,
        focusesWhenOn: Bool = false
    ) where Focus == Bool {
        self.placeholder = placeholder
        self.text = EditedText(text)
        self.font = font
        self.secret = secret
        self.invalid = invalid
        owner = .own(whenOn: focusesWhenOn)
    }

    /// A field whose focus the caller owns: it is focused when `focus` holds
    /// `value`.
    public init(
        placeholder: LocalizedStringKey? = nil,
        text: Binding<String>,
        focus: FocusState<Focus>.Binding,
        equals value: Focus,
        secret: Bool = false,
        invalid: Bool = false
    ) {
        self.placeholder = placeholder
        self.text = EditedText(text)
        font = .body
        self.secret = secret
        self.invalid = invalid
        owner = .shared(focus, value: value)
    }
}

/// Gives the editor its focus binding and updates the chrome when focus moves.
private struct BoxedFieldFocus<Focus: Hashable>: ViewModifier {
    let owner: BoxedField<Focus>.FocusOwner
    let invalid: Bool

    @FocusState
    private var ownFocus: Bool
    @Environment(\.isEnabled)
    private var isEnabled

    init(owner: BoxedField<Focus>.FocusOwner, invalid: Bool) {
        self.owner = owner
        self.invalid = invalid
    }

    func body(content: Content) -> some View {
        switch owner {
        case .own(let whenOn):
            chrome(
                content
                    .focused($ownFocus)
                    .task { if whenOn, isEnabled { ownFocus = true } }
                    .onChange(of: isEnabled) { _, on in
                        if whenOn, on { ownFocus = true }
                    },
                focused: ownFocus
            )
        case .shared(let binding, let value):
            chrome(
                content.focused(binding, equals: value),
                focused: binding.wrappedValue == value
            )
        }
    }

    private func chrome(_ content: some View, focused: Bool) -> some View {
        content.modifier(
            FieldChrome(focused: focused, style: .boxed, invalid: invalid)
        )
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
    }
}
