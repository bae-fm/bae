import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The Import tab with no folder watched: what to do, Import Folder, which opens
/// the folder picker, and Add Discogs Key while Discogs can't be asked.
struct MacImportEmptyState: View {
    @CountsBody(MacImportEmptyState.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        VStack(spacing: ThemeSpace.group) {
            Text("Add a folder to import music from")
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
            HStack(spacing: ThemeSpace.related) {
                MacButton("Import folder…") {
                    uiStore.setImportFolderPickerPresented(true)
                }
                AddDiscogsKeyButton()
            }
        }
        .padding(ThemeSpace.page)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}
