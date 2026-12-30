import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// A sheet that changes a playlist's name and who sees it. It holds the
/// name and sharing as the person changes them; the caller saves them and
/// passes where that save is in `state`.
struct MacPlaylistsEdit: View {
    @CountsBody(MacPlaylistsEdit.self)
    private var countsBody

    let state: EditPlaylistSheetState
    let onCancel: () -> Void
    let onSave: (_ name: String, _ sharing: BridgeSharing) -> Void

    @State
    private var name: String
    @State
    private var sharing: BridgeSharing

    init(
        state: EditPlaylistSheetState,
        onCancel: @escaping () -> Void,
        onSave: @escaping (_ name: String, _ sharing: BridgeSharing) -> Void
    ) {
        self.state = state
        self.onCancel = onCancel
        self.onSave = onSave
        _name = State(initialValue: state.name)
        _sharing = State(initialValue: state.sharing)
    }

    var body: some View {
        MacSheet("Edit playlist", width: 420) {
            VStack(
                alignment: .leading,
                spacing: ThemeSpace.related + ThemeSpace.line
            ) {
                PlaylistFields(name: $name, sharing: $sharing)
                if let error = state.write.error {
                    MacNotice(error: error)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { onCancel() }
                    .keyboardShortcut(.cancelAction)
                MacButton("Save", kind: .primary) { onSave(name, sharing) }
                    .keyboardShortcut(.defaultAction)
                    .disabled(
                        state.write.isRunning
                            || enteredNameIsBlank(text: name)
                    )
            }
        }
        .countsLayout(countsBody)
    }
}
