import AppKit
import BaeKit
import BaeKitViews
import FormFields
import MacServices
import SwiftUI

/// Plain text field with inline prefix completion — no dropdown.
/// Typing extends the typed prefix; the first case-insensitive
/// prefix-matching suggestion is inserted after the cursor with the
/// auto-filled tail selected. Tab / Enter / losing focus commits the
/// field value as-is (the selection just deselects — the text is
/// already there). Only an edit that puts text in completes: a deletion, an
/// undo, a redo and a value that a screen reader sets complete nothing.
struct AutocompleteTextField: View, @MainActor Equatable {
    @CountsBody(AutocompleteTextField.self)
    private var countsBody

    /// What the field shows. The field shows what the person types at once,
    /// and hands each change to `onTextChange`.
    let text: String
    /// Takes the field's text each time the person changes it, and each time
    /// a completion fills it.
    let onTextChange: (String) -> Void
    let placeholder: String
    let suggestions: [String]
    /// A request for the field to take the keyboard. A pending request
    /// (nonzero) is served when the field shows, and each new value once, so
    /// the same request asked again after the person clicked elsewhere is
    /// honoured while a redraw with an old one is not; `0` is no request.
    var focusRequest: Int = 0
    var onSubmit: (() -> Void)?
    /// The field gave the keyboard up — Tab, a click elsewhere, Enter. What
    /// it holds is what the person left in it.
    var onEditingEnded: (() -> Void)?

    @State
    private var focus = FieldFocus()
    /// Whether the field's editor has the keyboard, which the box shows.
    @State
    private var focused = false
    @Environment(\.isEnabled)
    private var isEnabled

    var body: some View {
        // A hidden line of the placeholder's type gives the box its height
        // and the field the whole width it is offered; the editor fills the
        // box, so its text sits inside the chrome's padding, as in every
        // boxed field.
        ThemeText.body.hiddenLine
            .modifier(FieldChrome(focused: focused, style: .boxed))
            .overlay {
                InlineCompletionTextFieldNS(
                    text: text,
                    onTextChange: onTextChange,
                    placeholder: placeholder,
                    suggestions: suggestions,
                    focus: focus,
                    focused: $focused,
                    onSubmit: onSubmit,
                    onEditingEnded: onEditingEnded,
                )
            }
            .opacity(isEnabled ? 1 : ThemeOpacity.off)
            // Served from here rather than from the update pass: taking the
            // keyboard ends another field's editing, whose handler writes
            // state. A field that is off takes no request.
            .onChange(of: focusRequest, initial: true) { _, request in
                if request != 0, isEnabled {
                    focus.request()
                }
            }
            .onTurnedOff {
                if focused {
                    focused = false
                    onEditingEnded?()
                }
            }
            .countsLayout(countsBody)
    }

    /// Whether the field shows what `other` shows: the same text,
    /// placeholder, suggestions and keyboard request. The callbacks are left
    /// out, so SwiftUI runs no body for a field whose values stay when its
    /// form runs its own; a caller gives a field whose callbacks would act
    /// differently a new identity instead, as the search pane does for each
    /// candidate.
    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.text == rhs.text && lhs.placeholder == rhs.placeholder
            && lhs.suggestions == rhs.suggestions
            && lhs.focusRequest == rhs.focusRequest
    }

    nonisolated static func completionSelectionRange(
        currentText: String,
        match: String
    ) -> NSRange {
        let start = (currentText as NSString).length
        let matchLength = (match as NSString).length
        guard start <= matchLength else {
            return NSRange(location: matchLength, length: 0)
        }
        return NSRange(location: start, length: matchLength - start)
    }
}

private struct InlineCompletionTextFieldNS: NSViewRepresentable {
    let text: String
    let onTextChange: (String) -> Void
    let placeholder: String
    let suggestions: [String]
    let focus: FieldFocus
    @Binding
    var focused: Bool
    var onSubmit: (() -> Void)?
    var onEditingEnded: (() -> Void)?
    @Environment(BugReports.self)
    var bugReports: BugReports?
    /// Shows the person the bug of a completion that the editor refused.
    @Environment(UiStore.self)
    var uiStore: UiStore?

    func makeNSView(context: Context) -> NSTextField {
        let field = context.coordinator.field
        field.onEditingChange = { [coordinator = context.coordinator] editing in
            if coordinator.parent.focused != editing {
                coordinator.parent.focused = editing
            }
        }
        field.focus = focus
        field.useAsBoxedEditor(
            cell: EditedInsetTextFieldCell(
                accent: context.environment.accentChoice,
                bugs: EditBugs(
                    reportingTo: bugReports,
                    onBug: { [coordinator = context.coordinator] in
                        coordinator.parent.uiStore?.showError($0)
                    }
                )
            )
        )
        field.font = ThemeText.body.nsFont
        field.textColor = NSColor(Theme.textPrimary)
        field.delegate = context.coordinator
        field.target = context.coordinator
        field.action = #selector(Coordinator.submit(_:))
        return field
    }

    func updateNSView(_ field: NSTextField, context: Context) {
        context.coordinator.parent = self
        guard let cell = field.cell as? EditedInsetTextFieldCell else {
            preconditionFailure("makeNSView installs an edited inset cell")
        }
        cell.insets = FieldChrome.padding(of: .boxed)
        cell.accent = context.environment.accentChoice
        field.startText(in: context.environment.layoutDirection)
        field.setBoxedPlaceholder(placeholder, font: ThemeText.body.nsFont)
        field.setAccessibilityLabel(placeholder)
        field.setTakesInput(context.environment.isEnabled)
        if field.stringValue != text {
            field.stringValue = text
            context.coordinator.userTypedPrefix = text
        }
    }

    /// Exactly the proposed size: the box the chrome drew.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: NSTextField,
        context: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }

    func makeCoordinator() -> Coordinator {
        Coordinator(parent: self)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: InlineCompletionTextFieldNS
        /// The field the representable shows, whose delegate this is.
        fileprivate let field = CompletingTextField()
        /// Tracks what the user has actually typed (vs. what we auto-
        /// filled and selected). The user "extends" the prefix by typing
        /// more characters; typing into the selected auto-filled tail
        /// replaces it and counts as extension too. Deleting or editing
        /// mid-text resets this and suppresses further completion until
        /// the user types forward again.
        fileprivate var userTypedPrefix: String = ""

        init(parent: InlineCompletionTextFieldNS) {
            self.parent = parent
        }

        func controlTextDidChange(_: Notification) {
            let currentText = field.stringValue
            parent.onTextChange(currentText)

            // Only an edit that puts text in completes. The text alone
            // doesn't say: "abc" is what typing "c" over the selected "cd" of
            // "abcd" leaves, and what Backspace after its "d" leaves.
            let editor = field.takeInsertingEditor()
            let typedBefore = userTypedPrefix
            userTypedPrefix = currentText
            guard
                let editor,
                currentText.hasPrefixIgnoringCase(typedBefore),
                currentText.count > typedBefore.count,
                let match = parent.suggestions.first(where: {
                    $0.count > currentText.count
                        && $0.hasPrefixIgnoringCase(currentText)
                })
            else {
                return
            }

            // The completion posts its own change, which hands it on. That
            // change finds all of the match typed, so it completes nothing.
            userTypedPrefix = match
            defer { userTypedPrefix = currentText }
            do throws(BridgeError) {
                try editor.replaceText(
                    with: match,
                    reportingTo: parent.bugReports
                )
            }
            catch {
                // A refused fill leaves nothing to select.
                parent.uiStore?.showError(error)
                return
            }
            editor.selectedRange =
                AutocompleteTextField
                .completionSelectionRange(
                    currentText: currentText,
                    match: match
                )
        }

        @objc
        func submit(_: NSTextField) {
            parent.onSubmit?()
        }

        func controlTextDidEndEditing(_: Notification) {
            parent.onEditingEnded?()
        }
    }
}

/// A field that knows whether the person's last edit put text in, from the
/// question its editor asks before each edit.
private final class CompletingTextField: UndimmedTextField, SetValueField {
    private weak var insertingEditor: NSTextView?
    /// Whether the edit under way types a screen reader's value, which is the
    /// whole value and takes no completion.
    private var takesSetValue = false

    func takeSetValue(_ type: () -> Void) {
        takesSetValue = true
        defer { takesSetValue = false }
        type()
    }

    /// The field editor of the edit whose change the field reports, when the
    /// person's edit put text in; nil for a deletion, an undo, a redo and a
    /// screen reader's value. Each edit
    /// answers once, so the change of an undo or a redo, which the editor
    /// asked nothing about, gets no earlier edit's answer.
    func takeInsertingEditor() -> NSTextView? {
        defer { insertingEditor = nil }
        return insertingEditor
    }

    override func textView(
        _ editor: NSTextView,
        shouldChangeTextIn range: NSRange,
        replacementString: String?
    ) -> Bool {
        insertingEditor =
            !takesSetValue && replacementString?.isEmpty == false
            ? editor : nil
        return super
            .textView(
                editor,
                shouldChangeTextIn: range,
                replacementString: replacementString
            )
    }
}

extension String {
    /// Whether the string starts with `prefix`, ignoring case by the rules of
    /// `locale` (in Turkish "I" matches "ı" and "İ" matches "i"). An empty
    /// prefix is a prefix of everything.
    public func hasPrefixIgnoringCase(
        _ prefix: String,
        locale: Locale = .current
    ) -> Bool {
        prefix.isEmpty
            || range(
                of: prefix,
                options: [.caseInsensitive, .anchored],
                locale: locale
            ) != nil
    }
}
