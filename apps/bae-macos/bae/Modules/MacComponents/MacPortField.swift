import BaeKit
import BaeKitViews
import FormFields
import MacServices
import SwiftUI

/// A port number for a server bae runs: a field five digits wide that takes
/// digits only. As made with a stored value, it saves on Return or on leaving
/// the field. As made with a draft, it edits the caller's text, which the
/// caller saves with its own button and on Return, with `onFieldSubmit`. It
/// takes what is wrong with the port from its row, which says so on its second
/// line.
public struct MacPortField: View {
    @CountsBody(MacPortField.self)
    private var countsBody

    /// Where the typed port goes.
    private enum Commit {
        /// The field edits a copy of the stored port and sends it on commit.
        case stored(
            String,
            onPutBack: (@MainActor () -> Void)?,
            onCommit: @MainActor (String) async -> CommitAnswer
        )
        /// The field edits the caller's text.
        case draft(Binding<String>)
    }

    private let commit: Commit
    /// The server can't use this port: the field's edge turns red.
    private let invalid: Bool

    /// A field over the port as stored, `value`, that sends the typed port to
    /// `onCommit`, and calls `onPutBack` when the person ends an edit with the
    /// stored port in the field.
    public init(
        value: String,
        invalid: Bool = false,
        onPutBack: (@MainActor () -> Void)? = nil,
        onCommit: @escaping @MainActor (String) async -> CommitAnswer
    ) {
        commit = .stored(value, onPutBack: onPutBack, onCommit: onCommit)
        self.invalid = invalid
    }

    /// A field over the caller's text.
    public init(draft: Binding<String>) {
        commit = .draft(draft)
        invalid = false
    }

    @Environment(BugReports.self)
    private var bugReports: BugReports?
    /// Shows the person the bug of a rewrite that lost their edit.
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    /// The most digits a port has.
    private static let digits = 5

    /// Five digits wide, as the widest digits set.
    private static let width: CGFloat = {
        let widest = String(repeating: "0", count: digits) as NSString
        let text = widest.size(withAttributes: [.font: ThemeText.body.nsFont])
        return ceil(text.width) + 2 * ThemeSpace.fieldInset + 4
    }()

    public var body: some View {
        field
            .tabularFieldDigits()
            .frame(width: Self.width)
            .accessibilityLabel(Text("Port"))
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        switch commit {
        case .stored(let value, let onPutBack, let onCommit):
            CommittedTextField(
                placeholder: "",
                value: value,
                fillsWidth: true,
                invalid: invalid,
                kind: .digits(upTo: Self.digits),
                onPutBack: onPutBack,
                onCommit: onCommit
            )
        case .draft(let text):
            BoxedField(
                text: text,
                kind: .plain(
                    rewrite: TextRewrite(
                        takingDigits: Self.digits,
                        bugs: EditBugs(
                            reportingTo: bugReports,
                            onBug: { [uiStore] in uiStore?.showError($0) }
                        )
                    )
                )
            )
        }
    }
}
