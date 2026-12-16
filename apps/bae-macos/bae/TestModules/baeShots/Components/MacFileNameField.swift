import BaeKit
import BaeKitServices
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacFileNameField`: the file name pattern with its preview, the folder
    /// pattern, and a pattern the name can't be made from.
    public static let macFileNameFieldScenes: [ShotScene] = [
        component("mac.component.file-name-field.file-name", height: 200) {
            ShotBox {
                MacFileNameField(
                    title: "File name",
                    readPattern: {
                        SaveNamePattern(
                            pieces: PreviewData.exportFilenamePieces,
                            error: nil
                        )
                    },
                    readPreviewSuffix: { ".flac" },
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
        component("mac.component.file-name-field.typed-text", height: 200) {
            ShotBox {
                MacFileNameField(
                    title: "Folder name",
                    readPattern: {
                        SaveNamePattern(
                            pieces: PreviewData.exportFolderPieces,
                            error: nil
                        )
                    },
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
        component("mac.component.file-name-field.error", height: 200) {
            ShotBox {
                MacFileNameField<BridgeSaveFolderPiece>(
                    title: "Folder name",
                    readPattern: {
                        SaveNamePattern(
                            pieces: [
                                .value(value: .artist), .text(text: " / "),
                                .value(value: .album),
                            ],
                            error: .forbiddenCharacter(character: "/")
                        )
                    },
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
    ]
}
