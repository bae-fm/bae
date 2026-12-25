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

    /// The focus of a field that owns it. This body hands it on and reads
    /// nothing of it, so a change to it runs this body no more.
    @State
    private var ownFocus = OwnFocus()

    public var body: some View {
        Group {
            let box =
                editor.modifier(
                    BoxedFieldFocus(
                        owner: owner,
                        ownFocus: ownFocus,
                        invalid: invalid
                    )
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

    private var editor: BoxedTextEditor {
        var editor = BoxedTextEditor(
            text: text.binding,
            kind: secret ? .secret : .plain(),
            placeholder: placeholder.map { String(localized: $0) },
            contentType: contentType
        )
        if case .own = owner { editor.ownFocus = ownFocus }
        return editor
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

/// The focus of a field that owns it.
@MainActor
@Observable
final class OwnFocus {
    /// Whether the person is typing in the field, as its editor reports.
    var editing = false
    /// What the field takes the keyboard through.
    let keyboard = FieldFocus()
}

/// Gives the editor its focus, puts it in the frame of a line of body type,
/// and draws the chrome round that line, ringed while the field has the focus.
/// A field that owns its focus draws the ring from `ownFocus`. A caller's
/// focus binding goes on the editor itself: on a view round it, SwiftUI does
/// not learn that the AppKit field took the keyboard.
private struct BoxedFieldFocus<Focus: Hashable>: ViewModifier {
    let owner: BoxedField<Focus>.FocusOwner
    let ownFocus: OwnFocus
    let invalid: Bool

    @Environment(\.isEnabled)
    private var isEnabled

    init(
        owner: BoxedField<Focus>.FocusOwner,
        ownFocus: OwnFocus,
        invalid: Bool
    ) {
        self.owner = owner
        self.ownFocus = ownFocus
        self.invalid = invalid
    }

    func body(content: Content) -> some View {
        switch owner {
        case .own(let whenOn):
            chrome(content, focused: ownFocus.editing)
                .takesKeyboardWhenOn(whenOn ? ownFocus.keyboard : nil)
                .onTurnedOff { ownFocus.editing = false }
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
