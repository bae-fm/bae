import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Save as pane's board (`mac.settings.save-as`): the Settings window
    /// on the pane, with its formats, its two name fields and their previews.
    static var saveAsSettingsScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.save-as",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(saveAsPane(PreviewData.configStore()))
            },
            ShotScene(
                id: "mac.settings.save-as.format-menu",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                formatMenuStage(PreviewData.configStore())
            },
            ShotScene(
                id: "mac.settings.save-as.last-format",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                formatMenuStage(
                    PreviewData.makeConfigStore(
                        libraryFullWidth: false,
                        savePresets: [PreviewData.savePresets[0]]
                    )
                )
            },
            ShotScene(
                id: "mac.settings.save-as.name-invalid",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(saveAsPane(slashInFolderName()))
            },
            ShotScene(
                id: "mac.settings.save-as.format-editor",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.attachedSheet(
                        formatEditor(PreviewData.savePresets[1]),
                        over: saveAsPane(PreviewData.configStore())
                    )
                )
                .awaitingSheet(atRest: true)
            },
            ShotScene(
                id: "mac.settings.save-as.format-name-taken",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                nameTakenStage()
            },
            ShotScene(
                id: "mac.settings.save-as.bit-depth-menu",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                popUpStage(
                    preset: PreviewData.savePresets[0],
                    entries: MacMenu(
                        PresetBitDepthRow.options,
                        selection: BridgeSaveBitDepth.sameAsSource,
                        select: { _ in }
                    )
                    .entries,
                    highlighted: 0,
                    at: CGPoint(x: 295, y: 106),
                    size: CGSize(width: 160, height: 56)
                )
            },
            ShotScene(
                id: "mac.settings.save-as.bitrate-menu",
                size: saveAsSize,
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                bitrateMenuStage()
            },
        ]
    }

    private static let saveAsSize = CGSize(width: 690, height: 600)

    /// The Settings window on Save as, which each scene of the pane draws or
    /// stands over.
    static func saveAsPane(_ configStore: ConfigStore) -> some View {
        SettingsWindowShot(
            on: .saveAs,
            page: MacSettingsSaveAs()
                .environment(configStore)
                .environment(Outputs.stub())
                .environment(SavePresetEditors())
                .environment(UiStore())
        )
    }

    /// The pane with the first format's ⋯ menu open.
    private static func formatMenuStage(_ configStore: ConfigStore)
        -> ShotStage
    {
        let canDelete = configStore.canDeleteSavePreset
        return ShotStage(
            OverWindow.menu(
                MacMenuInPlace({
                    FormatRowMenu.entries(
                        canDelete: canDelete,
                        edit: {},
                        delete: {}
                    )
                }),
                topTrailing: CGPoint(x: 30, y: 118),
                over: saveAsPane(configStore)
            )
        )
    }

    /// The configuration with a "/" typed into the folder name's pattern.
    private static func slashInFolderName() -> ConfigStore {
        let store = PreviewData.configStore()
        store.applySavingSnapshot(
            BridgeSaving(
                savePresets: store.savePresets,
                canDeleteSavePreset: store.canDeleteSavePreset,
                filenamePattern: store.filenamePattern,
                folderPattern: BridgeSaveFolderPattern(
                    pieces: [
                        .value(value: .artist), .text(text: " / "),
                        .value(value: .album),
                    ],
                    note: .invalid(error: .forbiddenCharacter(character: "/")),
                    addValues: LibrarySessionSeed.fake.saving.folderPattern
                        .addValues
                ),
                lastSavePreset: store.lastSavePreset,
            )
        )
        return store
    }

    private static func formatEditor(
        _ preset: BridgeSavePreset,
        rename:
            @escaping @MainActor (String) -> BridgeSavePresetWrite = { _ in
                .saved
            }
    ) -> some View {
        SavePresetEditor(
            preset: preset,
            writes: SavePresetWrites(),
            isPresented: { true },
            changeFormat: { _ in },
            changeQuality: { _ in },
            rename: { rename($0) }
        )
        .environment(UiStore())
    }

    /// The AAC format renamed to MP3, the name of another format: the name is
    /// typed into the sheet's field, and core's answer refuses it.
    private static func nameTakenStage() -> ShotStage {
        let taken = TakenName()
        return ShotStage(
            OverWindow.attachedSheet(
                formatEditor(
                    BridgeSavePreset(
                        id: "phone",
                        name: "AAC",
                        codec: .aac(bitrateKbps: 256)
                    )
                ) { _ in
                    taken.refused = true
                    return .nameTaken
                },
                over: saveAsPane(PreviewData.configStore())
            ),
            isDrawn: { host in taken.typeName("MP3", in: host) }
        )
        .awaitingSheet()
    }

    /// The edit sheet of `preset` with a pop-up of `entries` open over it, its
    /// top-left at `origin` from the sheet's.
    private static func popUpStage(
        preset: BridgeSavePreset,
        entries: [MacMenuEntry],
        highlighted: Int,
        at origin: CGPoint,
        size: CGSize
    ) -> ShotStage {
        ShotStage(
            OverWindow.attachedSheet(
                OverWindow.menu(
                    MacMenuInPlace(
                        { entries },
                        highlighted: highlighted,
                        kind: .popUp
                    ),
                    at: origin,
                    size: size,
                    overSheet: formatEditor(preset)
                ),
                over: saveAsPane(PreviewData.configStore())
            ),
            // The menu's window opens after the sheet's content is up.
            isDrawn: { host in
                host.window?.attachedSheet?.childWindows?.isEmpty == false
            }
        )
        .awaitingSheet(atRest: true)
    }

    /// The MP3 sheet with its Bitrate pop-up open, the highest rate picked.
    private static func bitrateMenuStage() -> ShotStage {
        guard let accepted = bridgeSaveFormatBitratesKbps(format: .mp3) else {
            preconditionFailure("MP3 has bitrates to pick from")
        }
        return popUpStage(
            preset: PreviewData.savePresets[1],
            entries: MacMenu(
                PresetBitrateRow.options(accepted),
                selection: UInt32(320),
                select: { _ in }
            )
            .entries,
            highlighted: accepted.count - 1,
            at: CGPoint(x: 333.5, y: -28),
            size: CGSize(width: 110, height: 320)
        )
    }
}

/// The name typed into a format's sheet, and whether core refused it.
@MainActor
private final class TakenName {
    var refused = false
    private var typed = false

    /// Takes the next step in the sheet of `host`'s window; true once the
    /// name is refused.
    func typeName(_ name: String, in host: NSView) -> Bool {
        guard let sheet = host.window?.attachedSheet,
            let content = sheet.contentView
        else { return false }
        if !typed {
            guard let field = SearchFocus.textFields(in: content).first,
                sheet.makeFirstResponder(field),
                let editor = field.currentEditor() as? NSTextView
            else { return false }
            editor.insertText(
                name,
                replacementRange: NSRange(
                    location: 0,
                    length: editor.string.utf16.count
                )
            )
            typed = true
            return false
        }
        // Leaving the field stores the name.
        sheet.makeFirstResponder(nil)
        return refused
    }
}
