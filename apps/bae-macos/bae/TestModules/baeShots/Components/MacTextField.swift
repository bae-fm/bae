import BaeKit
import SwiftUI

@testable import FormFields
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness
@testable import WelcomeScreen

extension ShotScene {
    /// `MacTextField`, a label beside a boxed field, with the note under it.
    public static var macTextFieldScenes: [ShotScene] {
        [
            textField("mac.component.text-field.resting"),
            textField("mac.component.text-field.focused", state: .focused),
            textField("mac.component.text-field.selected", state: .selected),
            textField("mac.component.text-field.empty", text: ""),
            textField(
                "mac.component.text-field.note",
                note: "People in this library see this name."
            ),
            textField(
                "mac.component.text-field.error",
                error: "Enter a name.",
                text: "",
                state: .invalid
            ),
            textField("mac.component.text-field.off", state: .off),
            textField("mac.component.text-field.secret", state: .secret),
            component(
                "mac.component.text-field.label-inside",
                width: previewWidth,
                height: 90
            ) {
                FieldColumn {
                    MacTextField("Name", labelHidden: true) {
                        BoxedField(placeholder: "Name", text: .constant(""))
                    }
                }
                .frame(width: previewWidth, alignment: .leading)
            },
            codeField("mac.component.text-field.code"),
            textField(
                "mac.component.text-field.label-column",
                labelColumn: true
            ),
        ]
    }

    /// The code field, as the Enter code screen draws it: a typed code in
    /// groups of four. A component's window is not the active app, so the
    /// field's request for the keyboard leaves it at rest, as the board draws
    /// it.
    private static func codeField(_ id: String) -> ShotScene {
        component(
            id,
            width: previewWidth,
            height: 90,
            // AppKit hands a key window's first text field the keyboard, and
            // the board draws this row's field with nobody on it.
            isDrawn: { host in
                host.window?.makeFirstResponder(nil)
                return !(host.window?.firstResponder is NSText)
            },
            view: { codeFieldRow() }
        )
    }

    @MainActor
    private static func codeFieldRow() -> some View {
        let form = enterCodeForm()
        form.edit(code: "Home music")
        return FieldColumn {
            MacTextField("Name") {
                CodeField(form: form)
            }
        }
        .frame(width: previewWidth, alignment: .leading)
    }

    /// How a text field's box stands.
    private enum FieldState {
        case resting, focused, selected, invalid, secret, off
    }

    private static func textField(
        _ id: String,
        note: LocalizedStringKey? = nil,
        error: String? = nil,
        text: String = "Home music",
        state: FieldState = .resting,
        labelColumn: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: previewWidth,
            height: 90,
            isDrawn: { host in caretPlaced(for: state, in: host, text: text) },
            view: {
                // A column of fields holds every label at the widest one's width;
                // the preview's is 90.
                FieldColumn(labelWidth: labelColumn ? 90 : nil) {
                    MacTextField(
                        "Name",
                        note: note,
                        error: error,
                        off: state == .off
                    ) {
                        BoxedField(
                            text: .constant(text),
                            kind: state == .secret ? .secret : .plain(),
                            invalid: state == .invalid,
                            focusesWhenOn: state == .focused
                                || state == .selected
                        )
                    }
                }
                .frame(width: previewWidth, alignment: .leading)
            }
        )
    }

    /// Whether the field's editor holds the selection the row shows. AppKit
    /// selects all of a field's text when the field takes the keyboard,
    /// which the selected row shows. The focused row is a field being typed
    /// in, so the capture moves the caret to the end of the text, with
    /// nothing selected. A row with no focus has no editor to wait for.
    @MainActor
    private static func caretPlaced(
        for state: FieldState,
        in host: NSView,
        text: String
    ) -> Bool {
        guard state == .focused || state == .selected else { return true }
        guard let editor = host.window?.firstResponder as? NSTextView else {
            return false
        }
        let length = (text as NSString).length
        let wanted =
            state == .focused
            ? NSRange(location: length, length: 0)
            : NSRange(location: 0, length: length)
        if editor.selectedRange() != wanted {
            editor.setSelectedRange(wanted)
        }
        return editor.selectedRange() == wanted
    }

    /// The width of a wide row of the preview, which the field fills.
    private static let previewWidth: CGFloat = 842
}
