import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPinField`, one box per digit of a receiver's PIN.
    public static let macPinFieldScenes: [ShotScene] = [
        pinField("mac.component.pin-field.empty", value: ""),
        pinField("mac.component.pin-field.focused", value: "48", focused: true),
        pinField("mac.component.pin-field.filled", value: "4821"),
        pinField(
            "mac.component.pin-field.error",
            value: "4821",
            error: "That PIN did not match."
        ),
        pinField(
            "mac.component.pin-field.error-selected",
            value: "4821",
            error: "That PIN did not match.",
            focused: true,
            selected: true
        ),
        pinField("mac.component.pin-field.off", value: "4821", off: true),
        pinField("mac.component.pin-field.six-digits", digits: 6, value: "482"),
    ]

    private static func pinField(
        _ id: String,
        digits: Int = 4,
        value: String,
        error: String? = nil,
        focused: Bool = false,
        selected: Bool = false,
        off: Bool = false
    ) -> ShotScene {
        component(
            id,
            height: error == nil ? 80 : 100,
            isDrawn: { host in
                editorPlaced(
                    focused: focused,
                    selected: selected,
                    in: host,
                    text: value
                )
            },
            view: {
                MacPinField(
                    digits: digits,
                    value: .constant(value),
                    error: error,
                    focusesWhenOn: focused
                )
                // The preview's field is as wide as its boxes; in a sheet the
                // field spans the column.
                .fixedSize()
                .disabled(off)
            }
        )
    }

    /// Whether the focused row's hidden editor has the keyboard, with its
    /// caret after the digits and nothing selected, or with every digit
    /// selected for a `selected` row: AppKit selects all of a field's text
    /// when the field takes the keyboard, a person typing a PIN has no digits
    /// selected, and a refused PIN stays selected. A row with no focus has no
    /// editor to wait for.
    @MainActor
    private static func editorPlaced(
        focused: Bool,
        selected: Bool,
        in host: NSView,
        text: String
    ) -> Bool {
        guard focused else { return true }
        guard let editor = host.window?.firstResponder as? NSTextView else {
            return false
        }
        let length = (text as NSString).length
        let wanted =
            selected
            ? NSRange(location: 0, length: length)
            : NSRange(location: length, length: 0)
        if editor.selectedRange() != wanted {
            editor.setSelectedRange(wanted)
        }
        return editor.selectedRange() == wanted
    }
}
