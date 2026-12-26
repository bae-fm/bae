import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI

/// Which text of a release a field writes.
enum ReleaseText: Equatable {
    /// A fact of the album or the pressing.
    case fact(BridgeCandidateEditField)
    case labelName(id: String)
    case catalogNumber(labelId: String)
    case barcode(id: String)
    /// A track's title, whose write names the audio under it.
    case trackTitle(id: String, file: BridgeAudioFile?)
}

/// One text of the release as a field. Two are equal when they write the same
/// text and show the same, so a run of their parent that changes something
/// else runs no body here. `removal` and `onCommit` follow from the text
/// written, in a form that is one release's, so they stay out of the
/// comparison, which SwiftUI cannot make of them.
struct ReleaseTextField: View, @MainActor Equatable {
    @CountsBody(ReleaseTextField.self)
    private var countsBody

    let writes: ReleaseText
    let value: String
    /// What assistive technology calls the field.
    let name: String
    let placeholder: String
    /// As `MacInlineField` takes it.
    var fitsValue = true
    var placeholderRole: CommittedTextField.PlaceholderRole = .hint
    var role: ThemeText = .body
    var textColor = NSColor(Theme.textPrimary)
    let editingCommands: EditingCommitCommands
    /// As `CommittedTextField` takes it.
    var removal: AnyPublisher<Void, Never>?
    let changeTasks: ChangeTasks
    let onCommit: @MainActor (String) async -> CommitAnswer

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.writes == rhs.writes && lhs.value == rhs.value
            && lhs.name == rhs.name && lhs.placeholder == rhs.placeholder
            && lhs.fitsValue == rhs.fitsValue
            && lhs.placeholderRole == rhs.placeholderRole
            && lhs.role == rhs.role && lhs.textColor == rhs.textColor
            && lhs.editingCommands === rhs.editingCommands
    }

    var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacInlineField(
            placeholder: placeholder,
            value: value,
            name: name,
            fitsValue: fitsValue,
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
