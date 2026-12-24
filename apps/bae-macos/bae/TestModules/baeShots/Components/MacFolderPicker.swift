import BaeKit
import BaeKitServices
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    #if BAE_OAUTH_PROVIDERS
        /// `MacFolderPicker` as its preview draws it, above the setup footer.
        public static let macFolderPickerScenes: [ShotScene] = [
            folderPicker(
                "mac.component.folder-picker.naming",
                dropbox(["Family", "Music", "Photos"]),
                isNaming: true,
                newFolderName: "bae"
            ),
            folderPicker(
                "mac.component.folder-picker.list",
                dropbox(["Family", "Music", "Photos"]),
                selected: "Music"
            ),
            folderPicker(
                "mac.component.folder-picker.name-taken",
                dropbox(["Family", "Music", "Photos"]),
                isNaming: true,
                newFolderName: "Music",
                isNameTaken: true
            ),
            folderPicker(
                "mac.component.folder-picker.made",
                dropbox(["Family", "Music", "Photos", "bae"]),
                selected: "bae"
            ),
            folderPicker(
                "mac.component.folder-picker.not-empty",
                dropbox(["Family", "Music", "Photos"]),
                selected: "Music",
                notEmpty: "Music"
            ),
            folderPicker(
                "mac.component.folder-picker.empty",
                dropbox([])
            ),
            folderPicker(
                "mac.component.folder-picker.onedrive",
                oneDrive(["Live", "Albums", "Mixes"]),
                selected: "Albums"
            ),
        ]

        public static func dropbox(_ names: [String]) -> FolderListing {
            FolderListing(
                provider: .dropbox,
                path: [],
                folders: names.map {
                    BridgeStorageFolder(
                        name: $0,
                        location: .dropbox(
                            location: .sharedFolder(namespaceId: $0),
                            accountLabel: nil,
                            folderLabel: nil
                        )
                    )
                }
            )
        }

        public static func oneDrive(_ names: [String]) -> FolderListing {
            func folder(_ name: String) -> BridgeStorageFolder {
                BridgeStorageFolder(
                    name: name,
                    location: .oneDrive(
                        driveId: "drive",
                        folderId: name,
                        accountLabel: nil,
                        folderLabel: nil
                    )
                )
            }
            return FolderListing(
                provider: .oneDrive,
                path: [folder("OneDrive"), folder("Music")],
                folders: names.map(folder)
            )
        }

        /// The folders a provider lists, and the path to them.
        public struct FolderListing {
            let provider: StorageFolderBrowser.Provider
            let path: [BridgeStorageFolder]
            let folders: [BridgeStorageFolder]
        }

        private static func folderPicker(
            _ id: String,
            _ listing: FolderListing,
            selected: String? = nil,
            isNaming: Bool = false,
            newFolderName: String = "",
            isNameTaken: Bool = false,
            notEmpty: String? = nil
        ) -> ShotScene {
            // A taken name is one the person typed, so the capture puts the
            // caret after it, where AppKit selects the text of a field that
            // takes the keyboard. The naming row's board draws its name
            // selected, as AppKit leaves it.
            component(
                id,
                width: 480,
                height: 440,
                isDrawn: { host in
                    guard isNaming else { return true }
                    return isNameTaken
                        ? ShotStage.caretAfterTypedText(in: host.window)
                        : ShotStage.selectsFieldText(in: host.window)
                },
                view: {
                    let named = { (name: String?) in
                        listing.folders.first { $0.name == name }
                    }
                    let folders = StorageFolderBrowser.Listing(
                        path: listing.path,
                        folders: listing.folders
                    )
                    MacFolderPicker(
                        browser: StorageFolderBrowser(
                            staged: listing.provider,
                            listing: folders,
                            nests: listing.provider == .oneDrive,
                            selected: named(selected),
                            isNaming: isNaming,
                            newFolderName: newFolderName,
                            isNameTaken: isNameTaken,
                            notEmpty: named(notEmpty)
                        ),
                        listing: folders
                    )
                }
            )
        }
    #else
        public static let macFolderPickerScenes: [ShotScene] = []
    #endif
}
