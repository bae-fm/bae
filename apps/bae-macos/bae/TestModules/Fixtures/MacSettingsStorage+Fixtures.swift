import BaeKit
import BaeKitServices
import Foundation
import SwiftUI

@testable import MacServices
@testable import SettingsWindow

/// The Storage pane over `store`, in a library kept at `storage`, as every
/// board state draws it.
@MainActor
func storageSettingsPreview(
    _ store: DeviceStorageStore,
    storage: BridgeStorageLocation? = nil
) -> some View {
    let configStore = PreviewData.makeConfigStore(
        libraryFullWidth: false,
        storage: storage
    )
    return MacSettingsStorage()
        .environment(store)
        .environment(configStore)
        .libraryHome(of: configStore)
        .environment(Downloads.stub())
        .environment(UiStore())
}
