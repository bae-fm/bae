import BaeKit
import BaeKitServices
import Foundation
import SwiftUI

@testable import MacServices
@testable import SettingsWindow

/// The Storage pane over `store`, as every board state draws it.
@MainActor
func storageSettingsPreview(_ store: DeviceStorageStore) -> some View {
    StorageSettingsTab()
        .environment(store)
        .environment(PreviewData.configStore())
        .environment(Downloads.stub())
        .environment(UiStore())
}
