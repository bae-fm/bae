import BaeKit
import SwiftUI

@testable import IosComponents
@testable import IosSync
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosCloudHome` on S3, with the key replaced, on Dropbox, on OneDrive
    /// and on iCloud.
    static var iosCloudHomeScenes: [ShotScene] {
        [
            component("ios.component.cloud-home.s3") {
                cloudHome(BoardSync.s3, keyId: BoardSync.oldKey)
            },
            component("ios.component.cloud-home.key-replaced") {
                IosCloudHome(
                    BoardSync.s3,
                    keyId: BoardSync.newKey,
                    onReplaceKey: {},
                    onOpenFolder: { _ in }
                ) {
                    S3KeyLineNotice(line: .saved(oldKey: BoardSync.oldKey), onDismiss: {})
                }
            },
            component("ios.component.cloud-home.dropbox") {
                cloudHome(BoardSync.dropbox)
            },
            component("ios.component.cloud-home.onedrive") {
                // The preview names the folder Music.
                cloudHome(
                    .oneDrive(
                        driveId: "drive-1",
                        folderId: "folder-1",
                        accountLabel: "name@example.com",
                        folderLabel: BridgeFolderLabel(
                            name: "Music",
                            webUrl: "https://onedrive.live.com/?id=folder-1"
                        )
                    )
                )
            },
            component("ios.component.cloud-home.icloud") {
                cloudHome(BoardSync.iCloud)
            },
        ]
    }

    private static func cloudHome(
        _ location: BridgeStorageLocation,
        keyId: String? = nil
    ) -> some View {
        IosCloudHome(location, keyId: keyId, onReplaceKey: {}, onOpenFolder: { _ in })
    }
}
