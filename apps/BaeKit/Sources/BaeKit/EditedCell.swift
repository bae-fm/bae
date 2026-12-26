#if os(macOS)
    import AppKit
    import OSLog

    private let editedCellLogger = Logger.bae("EditedCell")

    /// Where a field that a person edits sends a bug that loses their edit.
    public final class EditBugs: Sendable {
        public let reporter: BugReports?
        /// Shows the person that bug.
        public let show: @MainActor (BridgeError) -> Void

        public init(
            reportingTo reporter: BugReports?,
            onBug show: @escaping @MainActor (BridgeError) -> Void
        ) {
            self.reporter = reporter
            self.show = show
        }
    }

    /// A text field cell that a person edits, whose field editor selects and
    /// points its caret in the accent the person chose.
    public protocol EditedCell: NSTextFieldCell {
        var accent: AccentChoice { get set }
        var bugs: EditBugs { get }
    }

    /// A field that takes a value that a screen reader sets unlike text that
    /// the person types.
    public protocol SetValueField: NSTextField {
        /// Runs `type`, which types the screen reader's value into the field.
        func takeSetValue(_ type: () -> Void)
    }

    extension EditedCell {
        /// Colours the selection and caret of the field editor `editor`, which
        /// AppKit sets to the Mac's accent each time it sets the editor up. An
        /// editor with no selection to colour stays as it is, and the cell
        /// reports the bug.
        public func colouringSelection(of editor: NSText) -> NSText {
            guard let textView = editor as? NSTextView else {
                editedCellLogger.reportBug(
                    operation: "Colour a field's selection",
                    detail: AppBug(
                        "the field editor is no text view",
                        localDetail: "it is a \(Swift.type(of: editor))"
                    ),
                    to: bugs.reporter
                )
                return editor
            }
            textView.colourSelectionAndCaret(in: accent)
            return textView
        }

        /// Types `value` into the cell's field, which takes the focus, as the
        /// person would type it. AppKit's own setter changes the cell's text
        /// and tells the field's delegate nothing, so the app would show a
        /// value that it never stores. A field that is off takes none.
        public func typeAccessibilityValue(_ value: Any?) {
            guard isEnabled, isAccessibilityEnabled() else {
                editedCellLogger.debug(
                    "a field that is off takes no value from a screen reader"
                )
                return
            }
            guard let field = controlView as? NSTextField,
                let text = value as? String,
                // A field with an editor already has the focus.
                field.currentEditor() != nil
                    || field.window?.makeFirstResponder(field) == true,
                let editor = field.currentEditor() as? NSTextView
            else {
                bugs.show(
                    editedCellLogger.reportBug(
                        operation: "Set a field's value for a screen reader",
                        detail: AppBug(
                            "the field takes no editor, or the value is no text",
                            localDetail:
                                "the value is a \(Swift.type(of: value))"
                        ),
                        to: bugs.reporter
                    )
                )
                return
            }
            let whole = NSRange(
                location: 0,
                length: (editor.string as NSString).length
            )
            let type = {
                editor.insertText(text, replacementRange: whole)
            }
            if let field = field as? any SetValueField {
                field.takeSetValue(type)
            }
            else {
                type()
            }
        }

        /// `copy`, which `NSCell` made of this cell, with its own reference
        /// to `bugs`. `NSCell` copies a cell's stored properties bit for bit,
        /// so without one the copy's end releases the cell's `bugs`.
        public func retainingBugs(for copy: Any) -> Any {
            _ = Unmanaged.passRetained(bugs)
            return copy
        }
    }

    extension NSTextField {
        /// Gives the field `cell`, in which the person selects and edits.
        public func useEditedCell(_ cell: any EditedCell) {
            cell.isEditable = true
            cell.isSelectable = true
            self.cell = cell
        }
    }

    /// An edited cell that draws its text where AppKit's own cell does.
    public final class EditedTextFieldCell: NSTextFieldCell, EditedCell {
        public var accent: AccentChoice
        public let bugs: EditBugs

        public init(accent: AccentChoice, bugs: EditBugs) {
            self.accent = accent
            self.bugs = bugs
            super.init(textCell: "")
        }

        @available(*, unavailable)
        required init(coder _: NSCoder) {
            fatalError("init(coder:) has not been implemented")
        }

        public override func copy(with zone: NSZone? = nil) -> Any {
            retainingBugs(for: super.copy(with: zone))
        }

        public override func setUpFieldEditorAttributes(
            _ textObj: NSText
        ) -> NSText {
            colouringSelection(of: super.setUpFieldEditorAttributes(textObj))
        }

        public override func setAccessibilityValue(_ accessibilityValue: Any?) {
            typeAccessibilityValue(accessibilityValue)
        }
    }
#endif
