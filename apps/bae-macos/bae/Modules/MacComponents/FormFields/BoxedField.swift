import BaeKit
import BaeKitViews
import SwiftUI

/// A text field in the shared boxed chrome: the field's height, inset,
/// corners, fill and focus ring are `FieldChrome`'s, and its placeholder is
/// the tertiary colour. A field under a visible label has no placeholder,
/// since the label names it; its label names it to assistive technology.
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

    let placeholder: LocalizedStringResource?
    let text: TextEdits
    let secret: Bool
    let invalid: Bool
    let contentType: NSTextContentType?
    let owner: FocusOwner

    public var body: some View {
        Group {
            let box =
                editor.modifier(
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

    private var editor: some View {
        BoxedTextEditor(
            text: text.binding,
            kind: secret ? .secret : .plain(),
            placeholder: placeholder.map { String(localized: $0) },
            insets: BoxedTextEditor.bodyLineInsets,
            contentType: contentType
        )
    }

    /// A field that owns its focus, and takes the keyboard whenever it is
    /// on when `focusesWhenOn`.
    public init(
        placeholder: LocalizedStringResource? = nil,
        text: Binding<String>,
        secret: Bool = false,
        invalid: Bool = false,
        focusesWhenOn: Bool = false
    ) where Focus == Bool {
        self.placeholder = placeholder
        self.text = TextEdits(text)
        self.secret = secret
        self.invalid = invalid
        contentType = nil
        owner = .own(whenOn: focusesWhenOn)
    }

    /// A field whose focus the caller owns: it is focused when `focus` holds
    /// `value`.
    public init(
        placeholder: LocalizedStringResource? = nil,
        text: Binding<String>,
        focus: FocusState<Focus>.Binding,
        equals value: Focus,
        secret: Bool = false,
        invalid: Bool = false,
        contentType: NSTextContentType? = nil
    ) {
        self.placeholder = placeholder
        self.text = TextEdits(text)
        self.secret = secret
        self.invalid = invalid
        self.contentType = contentType
        owner = .shared(focus, value: value)
    }
}

/// Gives the editor its focus binding, puts it in the frame of a line of body
/// type, and draws the chrome round that line, ringed while the field has the
/// focus. The focus binding goes on the editor itself: on a view round it,
/// SwiftUI does not learn that the AppKit field took the keyboard.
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
            // SwiftUI's state gives the field the keyboard: a field that
            // takes it from AppKit as it enters its window does so before
            // SwiftUI follows it, and draws no ring.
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
        content.fillingLine(of: .body)
            .modifier(
                FieldChrome(focused: focused, style: .boxed, invalid: invalid)
            )
            .opacity(isEnabled ? 1 : ThemeOpacity.off)
    }
}
