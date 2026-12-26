import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// Above the pane of a release read from several folders: the folders it is
/// made of, and the action that reads them as releases of their own.
struct ImportCombinedSourceView: View {
    @CountsBody(ImportCombinedSourceView.self)
    private var countsBody
    @Environment(\.filePanels)
    private var filePanels

    let parts: [BridgeReleasePart]
    let canSeparate: Bool
    /// Whether the folder shown is the selected one.
    let isSelected: Reading<Bool>
    let onSeparate: () -> Void

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.edge) {
            Label("Combined folders", systemImage: "square.stack.3d.up")
                .themeText(.heading)
            Spacer()
            MacButton(
                kind: .secondary,
                menu: {
                    for part in parts {
                        MacMenuItem(verbatim: part.name) {
                            filePanels.reveal(folder: part.folderPath)
                        }
                    }
                }
            ) {
                Text("Source folders")
            }
            .fixedSize()
            MacButton("Keep as separate releases", action: onSeparate)
                .disabled(!canSeparate)
                .enabled(while: isSelected)
        }
        .padding(ThemeSpace.edge)
        .background(Theme.surfaceElevated)
        .countsLayout(countsBody)
    }
}
