import BaeKit
import SwiftUI

@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacStorageToolbar`, in the window's title bar.
    public static let macStorageToolbarScenes: [ShotScene] = [
        ShotScene(
            id: "mac.component.storage-toolbar.default",
            size: storageToolbarSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageToolbar(.showing())
        },
        ShotScene(
            id: "mac.component.storage-toolbar.inspector-on",
            size: storageToolbarSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageToolbar(.showing(inspector: true))
        },
        ShotScene(
            id: "mac.component.storage-toolbar.filtered",
            size: storageToolbarSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageToolbar(.showing(filter: .remote, search: "harbor"))
        },
        ShotScene(
            id: "mac.component.storage-toolbar.no-library",
            size: storageToolbarSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageToolbar(.unavailable)
        },
    ]

    /// The Storage Manager's toolbar, which only a window draws: an empty
    /// window of the toolbar's own.
    @MainActor
    private static func storageToolbar(
        _ controls: MacStorageToolbar.Controls
    ) -> ShotStage {
        ShotStage(
            Color.clear
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .modifier(MacStorageToolbar(controls: controls))
        )
    }

    private static let storageToolbarSize = CGSize(width: 842, height: 120)
}

extension MacStorageToolbar.Controls {
    /// The toolbar over a list shown as given, which nothing changes.
    @MainActor
    fileprivate static func showing(
        filter: BridgeStorageFilter = .all,
        search: String = "",
        inspector: Bool = false
    ) -> Self {
        .active(
            filter: .constant(filter),
            search: .constant(search),
            inspectorPresented: .constant(inspector),
            unknownSegment: { index in
                preconditionFailure("a shot chose segment \(index)")
            }
        )
    }
}
