import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import FormFields
import MacServices
import SwiftUI

/// One request to finish every active field edit in a view tree; the sender
/// waits for the writes subscribers add before replacing the values.
@MainActor
final class EditingCommitRequest {
    private var writes: [Task<CommitAnswer, Never>] = []

    func append(_ write: Task<CommitAnswer, Never>) {
        writes.append(write)
    }

    var hasWrites: Bool { !writes.isEmpty }

    func perform() async -> CommitAnswer {
        var answer = CommitAnswer.stored
        for write in writes {
            let written = await write.value
            if written == .notStored { answer = written }
        }
        return answer
    }
}

/// Commits and unfocuses active fields, waiting for their writes rather than
/// relying on SwiftUI's focus-change order, and answers whether core stored
/// them. A cancel of the caller leaves the writes running.
@MainActor
public final class EditingCommitCommands {
    public init() {}

    fileprivate let requests = PassthroughSubject<EditingCommitRequest, Never>()

    public func commitActiveEdits() async -> CommitAnswer {
        await request().perform()
    }

    /// Ask for the writes of the active field edits, without waiting for
    /// core's answers. Called from a task, each write is sent by a task made
    /// before this returns. Returns the wait for those answers, or nil when
    /// no field had a write to wait for.
    @discardableResult
    public func sendActiveEdits() -> Task<CommitAnswer, Never>? {
        let request = request()
        guard request.hasWrites else { return nil }
        return Task { await request.perform() }
    }

    /// Waits for `write`, what `sendActiveEdits` returned, and answers
    /// `stored` when no field had a write to wait for. A field may have sent
    /// its write before the calling command, as when it lost the focus: that
    /// write counts for itself, so the caller does not count while it waits.
    public static func answer(
        of write: Task<CommitAnswer, Never>?
    ) async -> CommitAnswer {
        guard let write else { return .stored }
        #if DEBUG
            let waiting = UnansweredCommand.current
            waiting?.changeWaits(by: 1)
            defer { waiting?.changeWaits(by: -1) }
        #endif
        return await write.value
    }

    private func request() -> EditingCommitRequest {
        let request = EditingCommitRequest()
        requests.send(request)
        return request
    }
}

extension View {
    /// Has each request to finish the edits of `commands` wait for `writes`
    /// too: those a command sent, which no field waits for.
    public func finishesWrites(
        of commands: EditingCommitCommands,
        _ writes: @escaping @MainActor () -> [Task<CommitAnswer, Never>]
    ) -> some View {
        onReceive(commands.requests) { request in
            for write in writes() { request.append(write) }
        }
    }
}

/// The latest write of a committed field's text, and core's answer to it. They
/// are outside the view's state, so that a write runs no body. A list whose
/// writes send the text of several fields keeps one for each of them.
@MainActor
public final class CommittedFieldWrites {
    fileprivate struct Write {
        let text: String
        let task: Task<CommitAnswer, Never>
        /// Where the write of later text puts itself when it replaces this
        /// one before core answered it.
        let replacement: Replacement
        /// `nil` while core has not answered.
        var answer: CommitAnswer?
        /// A stored value that arrived while the field kept this write's text.
        var heldBack: String?
    }

    @MainActor
    fileprivate final class Replacement {
        var task: Task<CommitAnswer, Never>?
    }

    /// The write in flight, or else the answered one.
    fileprivate var latest: Write?

    public init() {}

    /// The text the field shows in place of the stored value, because core has
    /// not stored it; `nil` while the field has none.
    public var unstoredText: String? {
        guard let latest, latest.answer != .stored else { return nil }
        return latest.text
    }
}

/// A text field for a value stored elsewhere, whose draft commits on blur,
/// Return, or, unless it saves only when finished, a pause in typing. The field
/// shows the stored value once it is left and core has stored its text, and
/// keeps text that core refused. Turning the field off blurs it.
public struct CommittedTextField: View {
    @CountsBody(CommittedTextField.self)
    private var countsBody

    /// What the placeholder is for.
    public enum PlaceholderRole {
        /// Says what goes here, and stays while the empty field is focused.
        case hint
        /// A fact sheet's mark for "nothing here": gone the moment the field
        /// is focused.
        case emptyMark
    }

    /// What text the field takes, and how it shows it.
    public enum Kind {
        /// Text shown as typed, of which `filter` keeps what the field takes.
        /// What it drops goes as it is typed.
        case plain(filter: @MainActor (String) -> String = { $0 })
        /// Text whose characters are shown as dots.
        case secret
    }

    let placeholder: String
    /// The stored value.
    let value: String
    /// What assistive technology calls the field, such as the row it sits
    /// in; `nil` leaves it to the placeholder.
    var name: String?
    var chrome: FieldChrome.Style = .boxed
    var fillsWidth = false
    /// The field's least width, chrome included, while it is empty, so there
    /// is something to click into.
    var emptyMinWidth: CGFloat?
    /// The text style of the value and the placeholder.
    var role: ThemeText = .body
    /// The typed value's color. The placeholder takes its own, by role.
    var textColor = NSColor(Theme.textPrimary)
    var placeholderRole: PlaceholderRole = .hint
    /// The field holds something that cannot be kept: its edge turns red.
    var invalid = false
    /// How the field shows its text, and what typing leaves of it.
    var kind: Kind = .plain()
    /// Sends what was typed only on Return, on leaving the field and on a
    /// commit request, for a value that is wrong until it is whole.
    var savesOnlyWhenFinished = false
    /// Set on surfaces that can replace the stored value while this field is
    /// focused.
    var editingCommands: EditingCommitCommands?
    /// The field's writes, where its caller reads what core has not stored.
    var keptWrites: CommittedFieldWrites?
    /// Send the typed value to wherever it lives, and answer whether it was
    /// stored there.
    let onCommit: @MainActor (String) async -> CommitAnswer

    public init(
        placeholder: String,
        value: String,
        name: String? = nil,
        chrome: FieldChrome.Style = .boxed,
        fillsWidth: Bool = false,
        emptyMinWidth: CGFloat? = nil,
        role: ThemeText = .body,
        textColor: NSColor = NSColor(Theme.textPrimary),
        placeholderRole: PlaceholderRole = .hint,
        invalid: Bool = false,
        kind: Kind = .plain(),
        savesOnlyWhenFinished: Bool = false,
        editingCommands: EditingCommitCommands? = nil,
        writes: CommittedFieldWrites? = nil,
        onCommit: @escaping @MainActor (String) async -> CommitAnswer
    ) {
        self.placeholder = placeholder
        self.value = value
        self.name = name
        self.chrome = chrome
        self.fillsWidth = fillsWidth
        self.emptyMinWidth = emptyMinWidth
        self.role = role
        self.textColor = textColor
        self.placeholderRole = placeholderRole
        self.invalid = invalid
        self.kind = kind
        self.savesOnlyWhenFinished = savesOnlyWhenFinished
        self.editingCommands = editingCommands
        keptWrites = writes
        self.onCommit = onCommit
        // The field shows the stored value from its first body run, so
        // that it does not run again to replace an empty draft as it appears.
        _draft = State(initialValue: value)
    }

    /// How long a pause counts as "done typing".
    static let commitDelay: Duration = .milliseconds(400)

    @Environment(\.debounceClock)
    private var clock
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var draft: String
    /// The wait for the person to stop typing, which each keystroke replaces.
    @State
    private var pause = CancellableTaskSlot()
    @State
    private var ownWrites = CommittedFieldWrites()
    /// Whether AppKit's field editor is in the field; setting it false ends
    /// the editing.
    @State
    private var focused = false
    @State
    private var suppressNextBlurCommit = false

    private var writes: CommittedFieldWrites { keptWrites ?? ownWrites }

    @ViewBuilder
    public var body: some View {
        Group {
            if let editingCommands {
                configuredField
                    .onReceive(editingCommands.requests) { request in
                        if focused {
                            suppressNextBlurCommit = true
                            focused = false
                        }
                        // A field without the focus takes part only while
                        // core has not stored its text.
                        else if writes.latest.map({ $0.answer == .stored })
                            ?? true
                        {
                            return
                        }
                        if let write = commit(draft) { request.append(write) }
                    }
            }
            else {
                configuredField
            }
        }
        .countsLayout(countsBody)
    }

    private var configuredField: some View {
        field
            .modifier(
                FieldChrome(focused: focused, style: chrome, invalid: invalid)
            )
            // Over the whole chrome, so the editor's frame is the box the
            // person sees and its text sits inside the chrome's padding.
            .overlay {
                CommittedTextEditor(
                    text: $draft,
                    kind: kind,
                    focused: $focused,
                    placeholder: placeholder,
                    placeholderRole: placeholderRole,
                    name: name,
                    role: role,
                    textColor: textColor,
                    insets: FieldChrome.padding(of: chrome),
                    onSubmit: { commit(draft) }
                )
            }
            .onTurnedOff { focused = false }
            .onAppear { show(value) }
            .onChange(of: value) { _, next in show(next) }
            .onChange(of: draft) { _, next in
                guard focused, !savesOnlyWhenFinished else { return }
                let clock = clock
                pause.replace {
                    try? await clock.sleep(for: Self.commitDelay)
                    guard !Task.isCancelled else { return }
                    commit(next)
                }
            }
            .onChange(of: focused) { _, isFocused in
                guard !isFocused else { return }
                if suppressNextBlurCommit {
                    suppressNextBlurCommit = false
                    return
                }
                commit(draft)
            }
    }

    /// The frame of a hidden Text of the same font and content, which the
    /// chrome pads and the editor fills, since a `TextField` can take a
    /// neighbour's height and clip. Its width is the Text's full width, up to
    /// the width proposed.
    private var field: some View {
        WidthUpToProposal {
            Text(verbatim: draft.isEmpty ? placeholder : draft)
                .font(Font(role.nsFont))
                .tracking(role.macOSTracking)
                .lineLimit(1)
                .hidden()
        }
        .frame(
            minWidth: draft.isEmpty
                ? emptyMinWidth.map {
                    $0 - 2 * FieldChrome.padding(of: chrome).width
                } : nil,
            maxWidth: fillsWidth ? .infinity : nil,
            alignment: .leading
        )
    }

    /// Sends `text` unless it is what is stored — a focus change over an
    /// untouched field is not an edit — or a write of it waits for core's
    /// answer. Returns the write of `text` that core has yet to answer, if
    /// there is one. The send counts from now.
    @discardableResult
    func commit(_ text: String) -> Task<CommitAnswer, Never>? {
        pause.cancel()
        var replaced: CommittedFieldWrites.Write?
        if let write = writes.latest, write.answer == nil {
            if write.text == text { return write.task }
            replaced = write
        }
        else if text == value {
            writes.latest = nil
            return nil
        }
        let replacement = CommittedFieldWrites.Replacement()
        let task = UnansweredCommand.task(counting: commandCount) {
            let answer = await onCommit(text)
            // A replaced write answers as the one that replaced it does.
            if let later = replacement.task { return await later.value }
            answered(answer)
            return answer
        }
        replaced?.replacement.task = task
        replaced?.task.cancel()
        // What this write sends replaces a value stored before it, so it
        // holds none back.
        writes.latest = CommittedFieldWrites.Write(
            text: text,
            task: task,
            replacement: replacement
        )
        return task
    }

    /// Takes core's answer to the latest write, and shows a stored value that
    /// arrived while the field waited for it.
    private func answered(_ answer: CommitAnswer) {
        writes.latest?.answer = answer
        if answer == .stored, let held = writes.latest?.heldBack {
            show(held)
        }
    }

    /// Shows the stored value, unless the field has the focus or keeps text
    /// that core has not stored.
    private func show(_ stored: String) {
        guard !focused else { return }
        if writes.unstoredText != nil {
            writes.latest?.heldBack = stored
        }
        else {
            draft = stored
        }
    }
}

/// Sizes its one child to the child's full width, up to the width proposed.
/// A `Text` too wide for its proposal answers with the width of its
/// truncated words, which is less than the proposal, so a field laid out from
/// it would end short of its column's edge.
private struct WidthUpToProposal: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        guard let child = subviews.first else { return .zero }
        let ideal = child.sizeThatFits(.unspecified)
        guard let offered = proposal.width else { return ideal }
        return CGSize(width: min(ideal.width, offered), height: ideal.height)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        subviews.first?
            .place(
                at: bounds.origin,
                anchor: .topLeading,
                proposal: ProposedViewSize(bounds.size)
            )
    }
}

/// The `NSTextField` a committed field edits in, sized to exactly what its
/// caller proposes: the frame of the Text that lays the field out.
private struct CommittedTextEditor: NSViewRepresentable {
    @Binding
    var text: String
    let kind: CommittedTextField.Kind
    @Binding
    var focused: Bool
    let placeholder: String
    let placeholderRole: CommittedTextField.PlaceholderRole
    let name: String?
    let role: ThemeText
    let textColor: NSColor
    /// How far the text sits inside the field's frame.
    let insets: NSSize
    let onSubmit: () -> Void
    @Environment(BugReports.self)
    private var bugReports: BugReports?
    /// Shows the person the bug of a rewrite that lost their edit.
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    func makeNSView(context: Context) -> NSTextField {
        let reportEditing = onEditingChange(context.coordinator)
        let field: NSTextField
        let cell: NSTextFieldCell
        switch kind {
        case .secret:
            field = SecureEditorField(onEditingChange: reportEditing)
            cell = InsetSecureTextFieldCell(textCell: "")
        case .plain(let filter):
            let editor = UndimmedTextField()
            editor.onEditingChange = reportEditing
            editor.rewrite = TextRewrite(
                keeping: filter,
                reportingTo: bugReports,
                onBug: { [coordinator = context.coordinator] in
                    coordinator.parent.uiStore?.showError($0)
                }
            )
            field = editor
            cell = InsetTextFieldCell(textCell: "")
        }
        field.useAsBoxedEditor(cell: cell)
        field.delegate = context.coordinator
        return field
    }

    private func onEditingChange(_ coordinator: Coordinator) -> (Bool) -> Void {
        { [coordinator] editing in
            if coordinator.parent.focused != editing {
                coordinator.parent.focused = editing
            }
        }
    }

    func updateNSView(_ field: NSTextField, context: Context) {
        context.coordinator.parent = self
        if field.stringValue != text {
            field.stringValue = text
        }
        guard let cell = field.cell as? any InsetCell else {
            preconditionFailure("makeNSView installs an inset cell")
        }
        cell.insets = insets
        field.font = role.nsFont
        field.textColor = textColor
        if role.macOSTracking != 0 { track(field) }
        // A disabled field refuses focus but is not AppKit-disabled, because
        // AppKit would dim its text to 50 percent; the view that disables the
        // field dims it to `ThemeOpacity.off`, as the boards draw every
        // disabled control. SwiftUI sets `isEnabled` from the environment
        // before this runs, so it is set back on here. The field stays
        // editable so it is still a text field to assistive technology.
        field.isEnabled = true
        field.setTakesInput(context.environment.isEnabled)
        field.setAccessibilityLabel(name)
        // The placeholder is the tertiary label colour in both roles; an
        // empty mark is gone while editing, so the caret sits alone at the
        // leading edge.
        let showsPlaceholder = placeholderRole == .hint || !focused
        if showsPlaceholder {
            field.setBoxedPlaceholder(
                placeholder,
                font: role.nsFont,
                tracking: role.macOSTracking
            )
        }
        else {
            field.placeholderAttributedString = nil
        }
        if !focused, (field as? any EditingField)?.isEditing == true {
            field.window?.makeFirstResponder(nil)
        }
    }

    /// Space the field's letters by the role's tracking, which `NSTextField`
    /// has no property for: in the field editor while it is in the field, and in
    /// the field's own string at rest.
    private func track(_ field: NSTextField) {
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
        style.lineBreakMode = .byTruncatingTail
        field.attributedStringValue = NSAttributedString(
            string: text,
            attributes: [
                .font: role.nsFont,
                .foregroundColor: textColor,
                .kern: role.macOSTracking,
                .paragraphStyle: style,
            ]
        )
    }

    /// Exactly the proposed size: the frame the Text laid out.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: NSTextField,
        context: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: CommittedTextEditor

        init(_ parent: CommittedTextEditor) {
            self.parent = parent
        }

        func controlTextDidChange(_ notification: Notification) {
            guard let field = notification.object as? NSTextField else {
                return
            }
            parent.text = field.stringValue
        }

        /// Return commits and keeps editing, since AppKit's own Return
        /// reports a blur and would send the value twice.
        func control(
            _ control: NSControl,
            textView: NSTextView,
            doCommandBy selector: Selector
        ) -> Bool {
            guard selector == #selector(NSResponder.insertNewline(_:)) else {
                return false
            }
            parent.onSubmit()
            return true
        }
    }

    /// A secure field that says what `EditingTextField` says, with the typed
    /// characters shown as dots.
    final class SecureEditorField: NSSecureTextField, EditingField {
        let onEditingChange: (Bool) -> Void

        init(onEditingChange: @escaping (Bool) -> Void) {
            self.onEditingChange = onEditingChange
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError("not from a nib") }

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
