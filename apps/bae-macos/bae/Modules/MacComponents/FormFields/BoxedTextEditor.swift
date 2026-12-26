import AppKit
import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The `NSTextField` a field of bae's own chrome edits in, sized to exactly
/// what its caller proposes: the frame of the Text that lays the field out.
/// SwiftUI's `TextField` can take the height of another field, also one of an
/// earlier window, and draw its line off its place.
public struct BoxedTextEditor: NSViewRepresentable {
    /// How the field shows its text.
    public enum Kind {
        /// Text shown as typed, or as `rewrite` rewrites it.
        case plain(rewrite: TextRewrite? = nil)
        /// Text whose characters are shown as dots.
        case secret
    }

    @Binding
    var text: String
    var kind: Kind
    /// Whether the person is typing in the field, for a caller that keeps
    /// that itself: setting it false ends the editing. A caller whose
    /// `FocusState` owns the focus passes none and applies `focused` to the
    /// editor.
    var focused: Binding<Bool>?
    /// The focus of a `BoxedField` that owns it: the field reports its
    /// editing there, and takes the keyboard when it is asked to there.
    var ownFocus: OwnFocus?
    var placeholder: String?
    /// What assistive technology calls the field.
    var name: String?
    var role: ThemeText
    var textColor: NSColor
    /// How far the text sits inside the field's frame.
    var insets: NSSize
    /// What AutoFill offers for the field. With none, it offers nothing for a
    /// plain field, and the saved passwords for a secret one.
    var contentType: NSTextContentType?
    @Environment(BugReports.self)
    var bugReports: BugReports?
    @Environment(UiStore.self)
    var uiStore: UiStore?

    public init(
        text: Binding<String>,
        kind: Kind = .plain(),
        focused: Binding<Bool>? = nil,
        placeholder: String? = nil,
        name: String? = nil,
        role: ThemeText = .body,
        textColor: NSColor = NSColor(Theme.textPrimary),
        insets: NSSize = .zero,
        contentType: NSTextContentType? = nil
    ) {
        _text = text
        self.kind = kind
        self.focused = focused
        self.placeholder = placeholder
        self.name = name
        self.role = role
        self.textColor = textColor
        self.insets = insets
        self.contentType = contentType
    }

    public func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    public func makeNSView(context: Context) -> NSTextField {
        let reportEditing = onEditingChange(context.coordinator)
        let accent = context.environment.accentChoice
        let field: NSTextField
        let cell: any EditedCell
        let bugs = EditBugs(
            reportingTo: bugReports,
            onBug: { [coordinator = context.coordinator] in
                coordinator.parent.uiStore?.showError($0)
            }
        )
        switch kind {
        case .secret:
            let secure = SecureEditorField(onEditingChange: reportEditing)
            secure.focus = ownFocus?.keyboard
            field = secure
            cell = InsetSecureTextFieldCell(accent: accent, bugs: bugs)
        case .plain(let rewrite):
            let editor = UndimmedTextField()
            editor.onEditingChange = reportEditing
            editor.rewrite = rewrite
            editor.focus = ownFocus?.keyboard
            field = editor
            cell = EditedInsetTextFieldCell(accent: accent, bugs: bugs)
        }
        field.useAsBoxedEditor(cell: cell)
        field.delegate = context.coordinator
        if let contentType { field.contentType = contentType }
        return field
    }

    private func onEditingChange(_ coordinator: Coordinator) -> (Bool) -> Void {
        { [coordinator] editing in
            if let own = coordinator.parent.ownFocus, own.editing != editing {
                own.editing = editing
            }
            guard let focused = coordinator.parent.focused else { return }
            if focused.wrappedValue != editing {
                focused.wrappedValue = editing
            }
        }
    }

    public func updateNSView(_ field: NSTextField, context: Context) {
        context.coordinator.parent = self
        context.coordinator.onSubmit = context.environment.fieldSubmit
        context.coordinator.onEscape = context.environment.fieldEscape
        if field.stringValue != text {
            field.stringValue = text
        }
        guard let cell = field.cell as? any InsetCell & EditedCell else {
            preconditionFailure("makeNSView installs an edited inset cell")
        }
        cell.insets = insets
        cell.accent = context.environment.accentChoice
        let font =
            context.environment.tabularFieldDigits
            ? role.tabularNSFont : role.nsFont
        field.font = font
        field.textColor = textColor
        field.startText(in: context.environment.layoutDirection)
        if role.macOSTracking != 0 { track(field, in: font) }
        // A disabled field refuses focus but is not AppKit-disabled, because
        // AppKit would dim its text to 50 percent; the view that disables the
        // field dims it to `ThemeOpacity.off`, as the boards draw every
        // disabled control. SwiftUI sets `isEnabled` from the environment
        // before this runs, so it is set back on here. The field stays
        // editable so it is still a text field to assistive technology.
        field.isEnabled = true
        field.setTakesInput(context.environment.isEnabled)
        field.setAccessibilityLabel(name)
        if let placeholder {
            field.setBoxedPlaceholder(
                placeholder,
                font: font,
                tracking: role.macOSTracking
            )
        }
        else {
            field.placeholderAttributedString = nil
        }
        if focused?.wrappedValue == false,
            (field as? any EditingField)?.isEditing == true
        {
            field.window?.makeFirstResponder(nil)
        }
    }

    /// Space the field's letters by the role's tracking, which `NSTextField`
    /// has no property for: in the field editor while it is in the field, and in
    /// the field's own string at rest.
    private func track(_ field: NSTextField, in font: NSFont) {
        if let editor = field.currentEditor() as? NSTextView,
            let storage = editor.textStorage
        {
            editor.typingAttributes[.kern] = role.macOSTracking
            storage.addAttribute(
                .kern,
                value: role.macOSTracking,
                range: NSRange(location: 0, length: storage.length)
            )
            return
        }
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = field.lineBreakMode
        style.alignment = field.alignment
        field.attributedStringValue = NSAttributedString(
            string: text,
            attributes: [
                .font: font,
                .foregroundColor: textColor,
                .kern: role.macOSTracking,
                .paragraphStyle: style,
            ]
        )
    }

    /// Exactly the proposed size: the frame the Text laid out.
    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: NSTextField,
        context: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }

    @MainActor
    public final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: BoxedTextEditor
        /// What Return does; `nil` leaves Return to AppKit.
        var onSubmit: LatestAction<@MainActor () -> Void>?
        /// What Escape does; `nil` leaves Escape to the views around the
        /// field.
        var onEscape: LatestAction<@MainActor () -> Void>?

        init(_ parent: BoxedTextEditor) {
            self.parent = parent
        }

        public func controlTextDidChange(_ notification: Notification) {
            guard let field = notification.object as? NSTextField else {
                return
            }
            parent.text = field.stringValue
        }

        /// A caller's Return keeps editing, since AppKit's own Return reports
        /// a blur, on which a committed field would send its value twice.
        public func control(
            _ control: NSControl,
            textView: NSTextView,
            doCommandBy selector: Selector
        ) -> Bool {
            let action: LatestAction<@MainActor () -> Void>? =
                switch selector {
                case #selector(NSResponder.insertNewline(_:)): onSubmit
                case #selector(NSResponder.cancelOperation(_:)): onEscape
                default: nil
                }
            guard let action else { return false }
            action.run()
            return true
        }
    }

    /// A secure field that says what `EditingTextField` says, with the typed
    /// characters shown as dots.
    final class SecureEditorField: NSSecureTextField, EditingField {
        let onEditingChange: (Bool) -> Void
        /// Served as `FocusingTextField` serves its own.
        var focus: FieldFocus? {
            didSet { focus?.attach(self) }
        }

        init(onEditingChange: @escaping (Bool) -> Void) {
            self.onEditingChange = onEditingChange
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError("not from a nib") }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            focus?.serve()
        }

        /// Never dimmed by AppKit, as `UndimmedTextField`.
        override var isEnabled: Bool {
            didSet {
                if !isEnabled { isEnabled = true }
            }
        }

        override func becomeFirstResponder() -> Bool {
            let became = super.becomeFirstResponder()
            if became { onEditingChange(true) }
            return became
        }

        override func textDidEndEditing(_ notification: Notification) {
            super.textDidEndEditing(notification)
            onEditingChange(false)
        }
    }
}
