import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// Modal for making a playlist. It holds the name typed and who sees the
/// playlist, Only me at first; the caller makes the playlist from them and
/// passes the error from a failed create.
struct NewPlaylistSheet: View {
    @CountsBody(NewPlaylistSheet.self)
    private var countsBody

    let error: DisplayError?
    let onCancel: () -> Void
    let onCreate: (_ name: String, _ sharing: BridgeSharing) -> Void

    @State
    private var name: String
    @State
    private var sharing: BridgeSharing

    init(
        name: String = "",
        sharing: BridgeSharing = .private,
        error: DisplayError?,
        onCancel: @escaping () -> Void,
        onCreate: @escaping (_ name: String, _ sharing: BridgeSharing) -> Void
    ) {
        _name = State(initialValue: name)
        _sharing = State(initialValue: sharing)
        self.error = error
        self.onCancel = onCancel
        self.onCreate = onCreate
    }

    var body: some View {
        MacSheet("New playlist", width: 420) {
            VStack(
                alignment: .leading,
                spacing: ThemeSpace.related + ThemeSpace.line
            ) {
                PlaylistFields(name: $name, sharing: $sharing)
                if let error {
                    MacNotice(error: error)
                }
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel") { onCancel() }
                    .keyboardShortcut(.cancelAction)
                MacButton("Create", kind: .primary) { onCreate(name, sharing) }
                    .keyboardShortcut(.defaultAction)
                    .disabled(enteredNameIsBlank(text: name))
            }
        }
        .countsLayout(countsBody)
    }
}
