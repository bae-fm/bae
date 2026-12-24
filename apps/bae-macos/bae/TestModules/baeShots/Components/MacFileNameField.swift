import BaeKit
import BaeKitServices
import FakeCore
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
            let pattern = LibrarySessionSeed.fakeFilenamePattern(
                codec: .flac(bitDepth: .sameAsSource)
            )
            ShotBox {
                MacFileNameField(
                    title: "File name",
                    pieces: pattern.pieces,
                    note: pattern.note,
                    addValues: pattern.addValues,
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
        component("mac.component.file-name-field.typed-text", height: 200) {
            let pattern = LibrarySessionSeed.fake.saving.folderPattern
            ShotBox {
                MacFileNameField(
                    title: "Folder name",
                    pieces: pattern.pieces,
                    note: pattern.note,
                    addValues: pattern.addValues,
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
        component("mac.component.file-name-field.error", height: 200) {
            ShotBox {
                MacFileNameField<BridgeSaveFolderPiece>(
                    title: "Folder name",
                    pieces: [
                        .value(value: .artist), .text(text: " / "),
                        .value(value: .album),
                    ],
                    note: .invalid(error: .forbiddenCharacter(character: "/")),
                    addValues: [
                        .albumYear, .releaseYear, .label, .catalogNumber,
                    ],
                    setPieces: { _ in },
                    fail: { _ in }
                )
            }
        },
    ]
}
