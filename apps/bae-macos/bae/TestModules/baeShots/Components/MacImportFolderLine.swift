import BaeKit
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportFolderLine`, one shot for each row of its preview.
    public static var macImportFolderLineScenes: [ShotScene] {
        [
            component(
                "mac.component.import-folder-line.default",
                page: true,
                width: 968,
                height: 50
            ) {
                MacImportFolderLine(
                    tab: .pending,
                    folderName: "Mara Quill - Low Tide Hours (1992) [FLAC]",
                    folderPaths: [],
                    onNavigateToPlacement: {}
                )
                .frame(width: 968, alignment: .leading)
            }
        ]
    }
}
