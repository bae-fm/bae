import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacS3KeyFields` empty, typed in and refused. The ID field takes the
    /// focus while it is empty and the secret field once the ID is typed, so
    /// the preview's "ID focused" with both typed is the ID field a person
    /// clicked back into.
    public static let macS3KeyFieldsScenes: [ShotScene] = [
        s3KeyFields("mac.component.s3-key-fields.empty", height: 130),
        s3KeyFields(
            "mac.component.s3-key-fields.typed",
            height: 130,
            accessKey: "AKIA4EXAMPLENEW",
            secretKey: "abcdefghijkl"
        ),
        s3KeyFields(
            "mac.component.s3-key-fields.refused",
            height: 200,
            accessKey: "AKIA4EXAMPLENEW",
            secretKey: "abcdefghijkl",
            refused: true
        ),
        s3KeyFields(
            "mac.component.s3-key-fields.id-focused",
            height: 130,
            accessKey: "AKIA4EXAMPLENEW",
            secretKey: "abcdefghijkl",
            idFocused: true
        ),
    ]

    private static func s3KeyFields(
        _ id: String,
        height: CGFloat,
        accessKey: String = "",
        secretKey: String = "",
        refused: Bool = false,
        idFocused: Bool = false
    ) -> ShotScene {
        // A typed secret is one the person typed, so the capture puts the
        // caret after it, where AppKit selects the text of a field that
        // takes the keyboard.
        component(
            id,
            width: 404,
            height: height,
            isDrawn: { host in
                if idFocused, !idFieldHasTheKeyboard(in: host) { return false }
                return secretKey.isEmpty
                    || ShotStage.caretAfterTypedText(in: host.window)
            },
            view: {
                MacS3KeyFields(
                    accessKey: .constant(accessKey),
                    secretKey: .constant(secretKey)
                ) {
                    if refused {
                        MacNotice(
                            title: String(localized: "Could not use this key"),
                            advice: String(
                                localized:
                                    "Check the access key ID and secret access key."
                            ),
                            error: nil,
                            look: .quiet
                        )
                    }
                }
            }
        )
    }

    /// Hands the ID field, the first field of the row, the keyboard, as a
    /// click into it does; true once it has it.
    @MainActor
    private static func idFieldHasTheKeyboard(in host: NSView) -> Bool {
        guard let window = host.window,
            let field = editableFields(in: host).first
        else { return false }
        func editsField() -> Bool {
            guard let editor = window.firstResponder as? NSTextView else {
                return false
            }
            return (editor.delegate as AnyObject?) === field
        }
        if !editsField() { window.makeFirstResponder(field) }
        return editsField()
    }

    /// The editable fields under `view`, in the order its subviews list
    /// them.
    @MainActor
    private static func editableFields(in view: NSView) -> [NSTextField] {
        view.subviews.flatMap { subview in
            if let field = subview as? NSTextField, field.isEditable {
                return [field]
            }
            return editableFields(in: subview)
        }
    }
}
