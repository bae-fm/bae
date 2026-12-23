import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The library being renamed (`id`), its in-progress name, whether that name
/// is being written, and the error from a failed rename. The object also drives
/// `.sheet(item:)`, and only the sheet reads what changes in it.
@MainActor
@Observable
final class RenameLibrarySheetState: Identifiable {
    let id: String
    var newName: String
    var isSaving = false
    var error: DisplayError?

    init(id: String, newName: String) {
        self.id = id
        self.newName = newName
    }
}

/// Modal for renaming a local library; the caller performs the rename and
/// writes any error into `state`. While the name saves, the sheet's field and
/// buttons are off.
struct MacSettingsLibraryRename: View {
    @CountsBody(MacSettingsLibraryRename.self)
    private var countsBody

    let state: RenameLibrarySheetState
    let onCancel: () -> Void
    let onCommit: () -> Void

    var body: some View {
        MacSheet("Rename library", width: 420) {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                FieldColumn {
                    MacTextField(
                        "New name",
                        note: "Everyone in the library sees this name.",
                        off: state.isSaving
                    ) {
                        BoxedField(
                            text: Binding(
                                get: { state.newName },
                                set: { state.newName = $0 }
                            )
                        )
                    }
                }
                if let error = state.error {
                    MacNotice(error: error)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { onCancel() }
                    .keyboardShortcut(.cancelAction)
                    .disabled(state.isSaving)
                MacButton("Rename", kind: .primary) { onCommit() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(
                        state.isSaving
                            || state.newName
                                .trimmingCharacters(
                                    in: .whitespacesAndNewlines
                                )
                                .isEmpty
                    )
            }
        }
        .countsLayout(countsBody)
    }
}
