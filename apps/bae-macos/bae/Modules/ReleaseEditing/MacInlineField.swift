import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// A text field drawn as its value, with the field's fill and edge appearing
/// while the pointer is over it or it has focus; it commits like
/// `CommittedTextField`.
struct MacInlineField: View {
    @CountsBody(MacInlineField.self)
    private var countsBody

    let placeholder: String
    /// The stored value, which the field shows while it is not focused.
    let value: String
    /// What assistive technology calls the field.
    var name: String?
    /// The field is as wide as its value, and `emptyWidth` while it is empty,
    /// so there is something to click into, and never wider than its column
    /// gives it: for a field in a list row or a heading. Any
    /// other field fills the width its column gives it, as the board's does.
    var fitsValue = false
    var role: ThemeText = .body
    var textColor = NSColor(Theme.textPrimary)
    var placeholderRole: CommittedTextField.PlaceholderRole = .hint
    var editingCommands: EditingCommitCommands?
    /// As `CommittedTextField` takes it.
    var removal: AnyPublisher<Void, Never>?
    /// Starts the task of each write of the typed value.
    var changeTasks: ChangeTasks = .uncounted
    /// Send the typed value to wherever it lives, and answer whether it was
    /// stored there.
    let onCommit: @MainActor (String) async -> CommitAnswer

    @Environment(\.isEnabled)
    private var isEnabled

    static let emptyWidth: CGFloat = 96

    var body: some View {
        // The field pulls out by its leading padding so its words keep the
        // column's edge, which leaves one that fills its column ending at the
        // column's trailing edge, as the board's does.
        field
            .padding(.leading, -FieldChrome.inlineHorizontalPadding)
            .opacity(isEnabled ? 1 : ThemeOpacity.off)
            .countsLayout(countsBody)
    }

    private var field: some View {
        CommittedTextField(
            placeholder: placeholder,
            value: value,
            name: name,
            chrome: .inline,
            fillsWidth: !fitsValue,
            emptyMinWidth: fitsValue ? Self.emptyWidth : nil,
            role: role,
            textColor: textColor,
            placeholderRole: placeholderRole,
            editingCommands: editingCommands,
            removal: removal,
            changeTasks: changeTasks,
            onCommit: onCommit
        )
    }
}
