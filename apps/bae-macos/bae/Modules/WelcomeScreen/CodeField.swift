import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import SwiftUI
import os.log

private let logger = Logger.bae("CodeField")

/// The field for a restore code or an invite, typed or pasted: several lines
/// tall and monospaced, showing the code in groups of four with a space
/// between, as Settings shows a restore code. An edit that moves the groups
/// keeps the caret after the character it followed. The field takes the
/// keyboard whenever it is on, and when its screen asks through the
/// `FieldFocus` the screen passes.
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
    /// What the field takes the keyboard through when its screen passes
    /// none. Each window that shows the field makes its own: a `FieldFocus`
    /// serves one field.
    @State
    private var ownFocus = FieldFocus()
    private let screenFocus: FieldFocus?

    private var focus: FieldFocus { screenFocus ?? ownFocus }

    init(form: BootstrapCodeForm, focus: FieldFocus? = nil) {
        self.form = form
        screenFocus = focus
    }

    /// The field's least height: three lines of the code.
    private static let leastHeight: CGFloat = 3 * 20

    var body: some View {
        CodeEditor(
            code: form.codeInput,
            placeholder: String(localized: "Restore code or invite"),
            onEdit: { form.edit(code: $0) },
            onBug: { form.show(bug: $0) },
            focused: $focused,
            focus: focus,
            bugReporter: bugReports
        )
        .takesKeyboardWhenOn(focus)
        .onTurnedOff { focused = false }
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
    let focus: FieldFocus
    let bugReporter: BugReports

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    func makeNSView(context: Context) -> EditingTextField {
        let coordinator = context.coordinator
        let field = EditingTextField()
        field.onEditingChange = { [coordinator] editing in
            if coordinator.parent.focused != editing {
                coordinator.parent.focused = editing
            }
        }
        let bugs = EditBugs(
            reportingTo: bugReporter,
            onBug: { [coordinator] in coordinator.parent.onBug($0) }
        )
        field.useEditedCell(
            EditedTextFieldCell(
                accent: context.environment.accentChoice,
                bugs: bugs
            )
        )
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
        field.startText(in: context.environment.layoutDirection)
        field.setBoxedPlaceholder(placeholder, font: ThemeText.mono.nsFont)
        field.setAccessibilityLabel(placeholder)
        field.stringValue = code
        field.delegate = coordinator
        // Groups the person's edit, with the caret where the same characters
        // put it.
        field.rewrite = TextRewrite(
            bugs: bugs,
            kept: { text, caret in
                let shown = bridgeCodeEditorText(code: text)
                return (shown.text, Int(shown.originalToDisplay[caret]))
            }
        )
        field.isEnabled = context.environment.isEnabled
        field.focus = focus
        return field
    }

    func updateNSView(_ field: EditingTextField, context: Context) {
        let coordinator = context.coordinator
        coordinator.parent = self
        guard let cell = field.cell as? EditedTextFieldCell else {
            preconditionFailure("makeNSView installs an edited cell")
        }
        cell.accent = context.environment.accentChoice
        if field.stringValue != code {
            field.stringValue = code
        }
        field.isEnabled = context.environment.isEnabled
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
            logger.reportBug(
                operation: "size the code field",
                detail: AppBug(
                    "the code field's cell copied to no cell",
                    localDetail: String(describing: nsView.cell)
                ),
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

        init(_ parent: CodeEditor) {
            self.parent = parent
        }

        /// Hands on the person's edit, which the field grouped.
        func controlTextDidChange(_ notification: Notification) {
            // Only the field this coordinator is the delegate of sends it.
            // Anything else is a bug that leaves the form as it was.
            guard let field = notification.object as? NSTextField else {
                let detail = AppBug(
                    "a code edit came from another object",
                    localDetail: String(describing: notification.object)
                )
                parent.onBug(
                    logger.reportBug(
                        operation: "edit a code",
                        detail: detail,
                        to: parent.bugReporter
                    )
                )
                return
            }
            parent.onEdit(field.stringValue)
        }
    }
}
