import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI
import os.log

private let logger = Logger.bae("CodeField")

/// The field for a restore code or an invite, typed or pasted: several lines
/// tall and monospaced, showing the code in groups of four with a space
/// between, as Settings shows a restore code. An edit that moves the groups
/// keeps the caret after the character it followed. The field takes the
/// keyboard whenever it is on.
struct CodeField: View {
    @CountsBody(CodeField.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm

    @Environment(BugReports.self)
    private var bugReports
    /// Whether the field's editor has the keyboard, which the box shows.
    @State
    private var focused = false

    /// The field's least height: three lines of the code.
    private static let leastHeight: CGFloat = 3 * 20

    var body: some View {
        CodeEditor(
            code: form.codeInput,
            placeholder: String(localized: "Restore code or invite"),
            onEdit: { form.edit(code: $0) },
            onBug: { form.show(bug: $0) },
            focused: $focused,
            bugReporter: bugReports
        )
        .frame(
            maxWidth: .infinity,
            minHeight: Self.leastHeight,
            alignment: .topLeading
        )
        .modifier(FieldChrome(focused: focused, style: .boxedMultiline))
        .countsLayout(countsBody)
    }
}

/// The code's editor: a field that wraps the code over as many lines as it
/// takes and groups it in the field's own editor as the person types, so the
/// caret stays after the character it followed. It hands each grouped edit
/// to `onEdit`, and shows `code` when the code changes another way, as a
/// scan changes it. A bug that loses an edit goes to `onBug`.
private struct CodeEditor: NSViewRepresentable {
    let code: String
    let placeholder: String
    let onEdit: (String) -> Void
    let onBug: (BridgeError) -> Void
    @Binding
    var focused: Bool
    let bugReporter: any BridgeBugReporter

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    func makeNSView(context: Context) -> EditingTextField {
        let coordinator = context.coordinator
        let field = EditingTextField()
        field.onEditingChange = { [coordinator] editing in
            // AppKit reports the focus while SwiftUI lays the field out.
            Task { @MainActor in
                if coordinator.parent.focused != editing {
                    coordinator.parent.focused = editing
                }
            }
        }
        field.isBordered = false
        field.isBezeled = false
        field.drawsBackground = false
        field.focusRingType = .none
        field.usesSingleLineMode = false
        field.cell?.isScrollable = false
        field.cell?.wraps = true
        field.lineBreakMode = .byWordWrapping
        field.font = ThemeText.mono.nsFont
        field.textColor = NSColor(Theme.textPrimary)
        field.setBoxedPlaceholder(placeholder, font: ThemeText.mono.nsFont)
        field.setAccessibilityLabel(placeholder)
        field.stringValue = code
        field.delegate = coordinator
        field.isEnabled = context.environment.isEnabled
        field.focus = coordinator.focus
        coordinator.focus.takeWhenTurnedOn(field.isEnabled)
        return field
    }

    func updateNSView(_ field: EditingTextField, context: Context) {
        let coordinator = context.coordinator
        coordinator.parent = self
        if field.stringValue != code {
            field.stringValue = code
        }
        field.isEnabled = context.environment.isEnabled
        coordinator.focus.takeWhenTurnedOn(field.isEnabled)
    }

    /// The width offered, and the height of the code's lines at that width.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: EditingTextField,
        context: Context
    ) -> CGSize? {
        let width = proposal.width ?? 0
        // A text field's cell always copies to a cell. Anything else is a
        // bug, and SwiftUI then gives the field its own size.
        guard let cell = nsView.cell?.copy() as? NSCell else {
            let detail =
                "the code field's cell \(String(describing: nsView.cell)) copied to no cell"
            logger.reportBug(
                operation: "size the code field",
                detail: detail,
                to: bugReporter
            )
            return nil
        }
        cell.stringValue = code
        let lines = cell.cellSize(
            forBounds: NSRect(
                x: 0,
                y: 0,
                width: width,
                height: .greatestFiniteMagnitude
            )
        )
        return CGSize(width: width, height: lines.height)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: CodeEditor
        let focus = FieldFocus()

        init(_ parent: CodeEditor) {
            self.parent = parent
        }

        /// Groups the person's edit in place, with the caret where the
        /// same characters put it, and hands the grouped code on.
        func controlTextDidChange(_ notification: Notification) {
            // Only the field this coordinator is the delegate of sends it,
            // while its editor has the keyboard. Anything else is a bug that
            // leaves the field as it was.
            guard let field = notification.object as? NSTextField,
                let editor = field.currentEditor() as? NSTextView
            else {
                let detail =
                    "a code edit came from \(String(describing: notification.object)) with no editor"
                parent.onBug(
                    logger.reportBug(
                        operation: "edit a code",
                        detail: detail,
                        to: parent.bugReporter
                    )
                )
                return
            }
            let typed = editor.string
            let shown = bridgeCodeEditorText(code: typed)
            if shown.text != typed {
                let caret = editor.selectedRange().upperBound
                editor.string = shown.text
                let moved = Int(shown.originalToDisplay[caret])
                editor.setSelectedRange(NSRange(location: moved, length: 0))
            }
            parent.onEdit(shown.text)
        }
    }
}
