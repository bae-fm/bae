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
    private var writes: [SentWrite] = []

    func append(_ write: SentWrite) {
        writes.append(write)
    }

    var hasWrites: Bool { !writes.isEmpty }

    /// Each write's answer, or that of the write of later text that replaced
    /// it.
    var latestAnswers: [WriteAnswer] { writes.map(\.latest) }

    /// Core's answer to the text of each write.
    var textAnswers: [WriteAnswer] { writes.map(\.text) }
}

/// A write a field or a command sent, and its two answers.
struct SentWrite {
    /// Core's answer to the text sent.
    let text: WriteAnswer
    /// That answer, or when a write of later text replaced this one before
    /// core answered it, the later write's.
    let latest: WriteAnswer
}

/// One answer of a write, and who waits for it.
struct WriteAnswer {
    let task: Task<CommitAnswer, Never>
    let waits: AnswerWaits

    /// Core's answer, once it has come.
    var value: CommitAnswer {
        get async { await task.value }
    }

    /// `stored` when each of `answers` is, once each has come.
    @MainActor
    static func all(_ answers: [WriteAnswer]) async -> CommitAnswer {
        var all = CommitAnswer.stored
        for answer in answers {
            let stored = await answer.value
            if stored == .notStored { all = .notStored }
        }
        return all
    }
}

/// The commands that wait for one answer of a write. In a debug build such a
/// command does not count while it waits (`UnansweredCommand`), unless it
/// sent the write: its own write is part of it, and stops counting by itself
/// while its call waits in a fake core. Whoever brings the answer ends the
/// waits, so that the commands count again before they go on.
@MainActor
final class AnswerWaits {
    #if DEBUG
        private enum State {
            case waiting([UnansweredCommand])
            /// Later text replaced the write: who waited here waits for the
            /// later write's answer.
            case movedTo(AnswerWaits)
            /// No command waits here any more: the answer has come, or a turn
            /// of `SerialCommands` counts the command that asks for it.
            case over
        }

        private var state = State.waiting([])
        /// The command that sent the write. A command counts until it is
        /// released, and a field keeps its latest write, so this is weak.
        private weak var sender = UnansweredCommand.current
    #endif

    /// The waits for the answer of a write that the command running now sends.
    init() {}

    /// The waits for a turn of `SerialCommands` taken for a request, which
    /// itself stops counting the command that asks for it.
    static func countedByItsTurn() -> AnswerWaits {
        let waits = AnswerWaits()
        #if DEBUG
            waits.state = .over
        #endif
        return waits
    }

    /// The command that runs now waits for the answer from now until it
    /// comes.
    func addCurrentCommand() {
        #if DEBUG
            if let command = UnansweredCommand.current { add(command) }
        #endif
    }

    /// The answer has come.
    func end() {
        #if DEBUG
            for command in close(as: .over) { stopWaiting(command) }
        #endif
    }

    /// Later text replaced the write before its answer: who waits here goes
    /// on waiting, for the answer `later` waits for.
    func move(to later: AnswerWaits) {
        #if DEBUG
            for command in close(as: .movedTo(later)) {
                // The new wait starts before the old one ends, so that the
                // command does not count between them.
                later.add(command)
                stopWaiting(command)
            }
        #endif
    }

    #if DEBUG
        private func add(_ command: UnansweredCommand) {
            switch state {
            case .waiting(let commands):
                if command !== sender { command.changeWaits(by: 1) }
                state = .waiting(commands + [command])
            case .movedTo(let later):
                later.add(command)
            case .over:
                break
            }
        }

        private func stopWaiting(_ command: UnansweredCommand) {
            if command !== sender { command.changeWaits(by: -1) }
        }

        /// Leaves `next` as the state, and returns who waited.
        private func close(as next: State) -> [UnansweredCommand] {
            defer { state = next }
            guard case .waiting(let commands) = state else { return [] }
            return commands
        }
    #endif
}

/// The writes one request asked for, whose answers
/// `EditingCommitCommands.answer(of:)` waits for.
public struct SentEdits {
    fileprivate let answers: [WriteAnswer]
}

/// Commits and unfocuses active fields, waiting for their writes rather than
/// relying on SwiftUI's focus-change order, and answers whether core stored
/// them. A cancel of the caller leaves the writes running.
@MainActor
public final class EditingCommitCommands {
    public init() {}

    fileprivate let requests = PassthroughSubject<EditingCommitRequest, Never>()

    public func commitActiveEdits() async -> CommitAnswer {
        await Self.answer(of: SentEdits(answers: request().latestAnswers))
    }

    /// Ask for the writes of the active field edits, without waiting for
    /// core's answers. Called from a task, each write is sent by a task made
    /// before this returns. Returns the wait for those answers, or nil when
    /// no field had a write to wait for.
    @discardableResult
    public func sendActiveEdits() -> SentEdits? {
        let request = request()
        guard request.hasWrites else { return nil }
        return SentEdits(answers: request.latestAnswers)
    }

    /// `sendActiveEdits` whose wait ends once core has answered the texts sent
    /// now, whatever the person types after. A command that keeps later writes
    /// behind it waits for this one.
    public func sendActiveTexts() -> SentEdits? {
        let request = request()
        guard request.hasWrites else { return nil }
        return SentEdits(answers: request.textAnswers)
    }

    /// Waits for `edits`, what `sendActiveEdits` or `sendActiveTexts`
    /// returned, and answers `stored` when no field had a write to wait for.
    ///
    /// A write that the calling command sent is part of it: in a debug build
    /// the command counts, except while the write's call waits in a fake core.
    /// A field may have sent its write before the command, as when it lost the
    /// focus, or later text may have replaced the command's write. While the
    /// command waits for such a write it does not count, and it counts again
    /// from core's answer on, before this returns.
    public static func answer(of edits: SentEdits?) async -> CommitAnswer {
        guard let edits else { return .stored }
        for answer in edits.answers { answer.waits.addCurrentCommand() }
        return await WriteAnswer.all(edits.answers)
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
            for write in writes() {
                let answer = WriteAnswer(
                    task: write,
                    waits: .countedByItsTurn()
                )
                request.append(SentWrite(text: answer, latest: answer))
            }
        }
    }
}

/// The latest write of a committed field's text, and core's answer to it. No
/// body reads them, so a write runs no body. They are a value: each init over
/// the same stored value makes an equal one, so SwiftUI finds no change in them
/// when a parent makes the field again.
@MainActor
private struct FieldWrites {
    struct Write {
        let text: String
        let sent: SentWrite
        let state: WriteState
    }

    /// What happens to a write after it is sent, which its task and the field
    /// share.
    @MainActor
    final class WriteState {
        /// The write of later text that replaced this one before core
        /// answered it.
        var replacement: SentWrite?
        /// `nil` while core has not answered.
        var answer: CommitAnswer?
        /// A stored value that arrived while the field kept this write's text.
        var heldBack: String?
    }

    /// The write in flight, or else the answered one.
    var latest: Write?
    /// The value that last reached the field. A write's task reads this one,
    /// since the `value` it captured is the one of its own time.
    var reached: String
    /// The newest stored value the field knows of: the value that last reached
    /// it, or the text core stored since. The read that hands a stored text
    /// back can arrive after core's answer.
    var stored: String
    /// The last text the field and the store both had: the stored value the
    /// field showed, or the text core last stored. A text equal to it has
    /// nothing to send, also when the stored value has changed since.
    var agreed: String

    /// The writes of a field made over `stored`, which it shows.
    init(stored: String) {
        reached = stored
        self.stored = stored
        agreed = stored
    }

    /// Records core's answer to the write of `text`, which no later write
    /// replaced. Once core has stored the text, returns the stored value for
    /// the field to take: one that arrived while it waited for the answer, or
    /// else the text.
    mutating func answered(
        _ answer: CommitAnswer,
        to text: String,
        _ state: WriteState
    ) -> String? {
        state.answer = answer
        guard answer == .stored else { return nil }
        agreed = text
        stored = text
        return state.heldBack ?? text
    }
}

/// A text that a field draws in place of its stored value. An object, so that a
/// change of its standing, which alone changes nothing the field draws, runs no
/// body.
@MainActor
private final class KeptText {
    enum Standing {
        /// Over each stored value: the person edits the text, or core has not
        /// stored it.
        case overAny
        /// While the stored value is this one.
        case over(String)
        /// A stored value has replaced the text, for good.
        case replaced
    }

    let text: String
    var standing = Standing.overAny

    init(_ text: String) {
        self.text = text
    }

    func stands(over value: String) -> Bool {
        switch standing {
        case .overAny: true
        case .over(let stored): value == stored
        case .replaced: false
        }
    }
}

/// A text field for a value stored elsewhere, whose typed text commits on blur,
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
        /// Text shown as typed.
        case plain
        /// At most `upTo` ASCII digits, as `TextRewrite` takes them.
        case digits(upTo: Int)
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
    var kind: Kind = .plain
    /// Sends what was typed only on Return, on leaving the field and on a
    /// commit request, for a value that is wrong until it is whole.
    var savesOnlyWhenFinished = false
    /// Set on surfaces that can replace the stored value while this field is
    /// focused.
    var editingCommands: EditingCommitCommands?
    /// Set on a field of a row that can be removed: at each value, the field
    /// with the focus sends the text it has not sent, so that core has it
    /// before the row's removal.
    var removal: AnyPublisher<Void, Never>?
    /// Starts the task of each write of the typed value.
    var changeTasks: ChangeTasks = .uncounted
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
        kind: Kind = .plain,
        savesOnlyWhenFinished: Bool = false,
        editingCommands: EditingCommitCommands? = nil,
        removal: AnyPublisher<Void, Never>? = nil,
        changeTasks: ChangeTasks = .uncounted,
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
        self.removal = removal
        self.changeTasks = changeTasks
        self.onCommit = onCommit
        _writes = State(initialValue: FieldWrites(stored: value))
    }

    /// How long a pause counts as "done typing".
    static let commitDelay: Duration = .milliseconds(400)

    @Environment(\.debounceClock)
    private var clock
    @Environment(\.commandCount)
    private var commandCount
    @Environment(BugReports.self)
    private var bugReports: BugReports?
    /// Shows the person the bug of a rewrite that lost their edit.
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    /// The text the field draws in place of `value`, if it keeps one.
    @State
    private var kept: KeptText?
    /// The wait for the person to stop typing, which each keystroke replaces.
    @State
    private var pause = CancellableTaskSlot()
    @State
    private var writes: FieldWrites
    /// Whether AppKit's field editor is in the field; setting it false ends
    /// the editing.
    @State
    private var focused = false
    @State
    private var suppressNextBlurCommit = false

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
                        else if writes.latest.map({
                            $0.state.answer == .stored
                        }) ?? true {
                            return
                        }
                        if let write = commit(shownText) {
                            request.append(write)
                        }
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
                BoxedTextEditor(
                    text: Binding(get: { shownText }, set: { keep($0) }),
                    kind: editorKind,
                    focused: Binding(
                        get: { focused },
                        set: { editing in
                            // A value that arrives during the editing does
                            // not replace the text.
                            if editing { keep(shownText) }
                            focused = editing
                        }
                    ),
                    placeholder: shownPlaceholder,
                    name: name,
                    role: role,
                    textColor: textColor,
                    insets: FieldChrome.padding(of: chrome)
                )
                .onFieldSubmit { commit(shownText) }
            }
            .onTurnedOff { focused = false }
            .onReceive(removal ?? Empty().eraseToAnyPublisher()) {
                if focused, writes.latest?.text != shownText {
                    commit(shownText)
                }
            }
            .onAppear { take(value) }
            .onChange(of: value) { _, next in take(next) }
            .onChange(of: shownText) { _, next in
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
                commit(shownText)
            }
    }

    /// How the editor shows the text, and what typing leaves of it.
    private var editorKind: BoxedTextEditor.Kind {
        switch kind {
        case .secret:
            .secret
        case .plain:
            .plain()
        case .digits(let limit):
            .plain(
                rewrite: TextRewrite(
                    takingDigits: limit,
                    bugs: EditBugs(
                        reportingTo: bugReports,
                        onBug: { [uiStore] in uiStore?.showError($0) }
                    )
                )
            )
        }
    }

    /// The placeholder is the tertiary label colour in both roles; an empty
    /// mark is gone while editing, so the caret sits alone at the leading
    /// edge.
    private var shownPlaceholder: String? {
        placeholderRole == .hint || !focused ? placeholder : nil
    }

    /// The frame of a hidden Text of the same font and content, which the
    /// chrome pads and the editor fills, since a `TextField` can take the
    /// height of another field, also one of an earlier window, and clip. Its
    /// width is the Text's full width, up to the width proposed.
    private var field: some View {
        WidthUpToProposal {
            Text(verbatim: shownText.isEmpty ? placeholder : shownText)
                .font(Font(role.nsFont))
                .tracking(role.macOSTracking)
                .lineLimit(1)
                .hidden()
        }
        .frame(
            minWidth: shownText.isEmpty
                ? emptyMinWidth.map {
                    $0 - 2 * FieldChrome.padding(of: chrome).width
                } : nil,
            maxWidth: fillsWidth ? .infinity : nil,
            alignment: .leading
        )
    }

    /// Sends `typed`, or for digits the number it writes, unless it is what
    /// is stored — a focus change over an untouched field is not an edit — or
    /// a write of it waits for core's answer. A digits field without the focus
    /// shows that number. Returns the write of it that core has yet to answer,
    /// if there is one. The send counts from now.
    @discardableResult
    func commit(_ typed: String) -> SentWrite? {
        pause.cancel()
        let text = sentText(for: typed)
        var replaced: FieldWrites.Write?
        if let write = writes.latest, write.state.answer == nil {
            if write.text == text { return write.sent }
            replaced = write
        }
        else if text == writes.stored || text == writes.agreed {
            writes.latest = nil
            // A stored value that arrived while the field had the focus.
            show(writes.stored)
            return nil
        }
        let state = FieldWrites.WriteState()
        let textWaits = AnswerWaits()
        let latestWaits = AnswerWaits()
        let answerToText = changeTasks.start(counting: commandCount) {
            let answer = await onCommit(text)
            textWaits.end()
            if let later = state.replacement {
                latestWaits.move(to: later.latest.waits)
            }
            else {
                latestWaits.end()
                if let stored = writes.answered(answer, to: text, state) {
                    show(stored)
                }
            }
            return answer
        }
        let sent = SentWrite(
            text: WriteAnswer(task: answerToText, waits: textWaits),
            latest: WriteAnswer(
                task: Task {
                    let answer = await answerToText.value
                    // A replaced write answers as the one that replaced it
                    // does.
                    guard let later = state.replacement else { return answer }
                    return await later.latest.value
                },
                waits: latestWaits
            )
        )
        replaced?.state.replacement = sent
        replaced?.sent.text.task.cancel()
        // What this write sends replaces a value stored before it, so it
        // holds none back.
        writes.latest = FieldWrites.Write(
            text: text,
            sent: sent,
            state: state
        )
        return sent
    }
}

/// The text the field draws: its stored value, or a text it keeps over it.
extension CommittedTextField {
    /// The text the field draws.
    private var shownText: String {
        guard let kept, kept.stands(over: value) else { return value }
        return kept.text
    }

    /// Draws `text` until a stored value replaces it.
    private func keep(_ text: String) {
        if let kept, kept.text == text, kept.stands(over: writes.reached) {
            kept.standing = .overAny
        }
        else {
            kept = KeptText(text)
        }
    }

    /// Takes a value that reaches the field.
    private func take(_ value: String) {
        writes.reached = value
        show(value)
    }

    /// Takes the stored value, and shows it unless the field has the focus or
    /// keeps text that core has not stored.
    private func show(_ stored: String) {
        writes.stored = stored
        guard !focused else { return }
        if let write = writes.latest, write.state.answer != .stored {
            write.state.heldBack = stored
        }
        else {
            giveWay(to: stored)
            writes.agreed = stored
        }
    }

    /// Has the kept text give way to `stored`, unless it is that text. A text
    /// typed over one core has just stored stays until the stored value
    /// reaches the field, so that leaving the field still sends it.
    private func giveWay(to stored: String) {
        guard let kept else { return }
        if !kept.stands(over: writes.reached) {
            // The field draws the value, and draws it still if the value
            // returns to the one before.
            kept.standing = .replaced
        }
        else if kept.text == stored {
            kept.standing = .over(writes.reached)
        }
        else if stored == writes.reached {
            self.kept = nil
        }
    }
}

extension CommittedTextField {
    /// `digits` with no zeros in front, one zero for a text of zeros, and an
    /// empty text as it is.
    public static func number(writtenBy digits: String) -> String {
        let significant = digits.drop { $0 == "0" }
        return significant.isEmpty
            ? String(digits.prefix(1)) : String(significant)
    }

    /// The text that a commit of `typed` sends: for digits, the number it
    /// writes, which a field without the focus also shows.
    private func sentText(for typed: String) -> String {
        guard case .digits = kind else { return typed }
        let number = Self.number(writtenBy: typed)
        if !focused, number != shownText { keep(number) }
        return number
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
