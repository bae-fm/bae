import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import MacServices
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Save as settings interactions")
struct SaveAsSettingsInteractionTests {
    @Test("Turning off Embed cover art clears its switch")
    func disablingEmbeddedCoverClearsItsSwitch() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.changeSwitch(
                "Embed cover art",
                to: false,
                .toggleSettingsEmbedCover,
                calls: [RecordedCall("setSaveEmbedCover", "false")]
            )
        }
    }

    @Test("Turning off Cover image in the folder clears its switch")
    func disablingCoverFileClearsItsSwitch() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.changeSwitch(
                "Cover image in the folder",
                to: false,
                .toggleSettingsCoverFile,
                calls: [RecordedCall("setSaveCoverFile", "false")]
            )
        }
    }

    @Test("Turning off Loudness tags clears its switch")
    func disablingLoudnessTagsClearsItsSwitch() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.reveal("Loudness tags", role: kAXCheckBoxRole)
            try await settings.changeSwitch(
                "Loudness tags",
                to: false,
                .toggleSettingsLoudnessTags,
                calls: [RecordedCall("setSaveLoudnessTags", "false")]
            )
        }
    }

    @Test("Add format creates a FLAC format and shows its editor")
    func addingAFormatShowsItsEditor() async throws {
        let preset = BridgeSavePreset(
            id: "flac-2",
            name: "FLAC (2)",
            codec: .flac(bitDepth: .sameAsSource)
        )
        try await SettingsInteractionWindow.open(
            .saveAs,
            prepare: { app in
                app.handle.fakeSettings.newFormat.change { $0 = preset }
                app.handle.fakeSettings.holdFirstPreset(id: preset.id)
            },
            body: { settings in
                try await settings.withKeyFocus {
                    let add = try settings.control(
                        "Add format…",
                        role: kAXButtonRole
                    )
                    let fakeSettings = settings.app.handle.fakeSettings
                    defer { fakeSettings.oweHeldPreset() }
                    try await settings.interact(
                        .addSettingsSaveFormat,
                        calls: [
                            RecordedCall("addNewSavePreset", "0"),
                            RecordedCall("subscribeSavePreset", preset.id),
                        ]
                    ) {
                        try settings.click(add)
                        try await settings.settled()
                        try #require(
                            settings.window.attachedSheet?.isKeyWindow == true
                        )
                        fakeSettings.oweHeldPreset()
                    } check: {
                        let sheet = try #require(settings.window.attachedSheet)
                        try settings.expectChoice(
                            "FLAC",
                            in: "Format",
                            of: sheet
                        )
                    }
                }
            }
        )
    }

    @Test("Clicking a format shows its codec and bit depth")
    func clickingAFormatShowsItsSettings() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let label = try formatLabel("FLAC", in: settings)
                try await settings.interact(
                    .openSettingsSaveFormat,
                    calls: [RecordedCall("subscribeSavePreset", "flac")]
                ) {
                    try settings.click(label)
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectChoice("FLAC", in: "Format", of: sheet)
                    try settings.expectChoice(
                        BridgeSaveBitDepth.sameAsSource.label,
                        in: "Bit depth",
                        of: sheet
                    )
                }
            }
        }
    }

    @Test("Choosing WAV renames the default format and shows WAV")
    func choosingWavChangesTheCodecAndName() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                settings.app.handle.fakeSettings.answerFormatChange(
                    of: "flac",
                    to: .wav,
                    with: BridgeSavePreset(
                        id: "flac",
                        name: "WAV",
                        codec: .wav(bitDepth: .sameAsSource)
                    )
                )
                let codec = BridgeSaveCodec.wav(bitDepth: .sameAsSource)
                settings.app.handle.fakeSettings.answerFilenamePreview(
                    of: codec,
                    with: LibrarySessionSeed.fakeFilenamePattern(codec: codec)
                )
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .changeSettingsSaveCodec,
                    calls: [
                        RecordedCall(
                            "changeSavePresetFormat",
                            "flac, \(BridgeSaveFormat.wav), \(Outputs.zeroDigit)"
                        )
                    ],
                    window: sheet
                ) {
                    try settings.expectText("WAV")
                    try settings.expectText("Preview: 04 Track title.wav")
                }
            }
        }
    }

    @Test("Choosing 16 bits shows it in the Bit depth pop-up")
    func choosingSixteenBitsShowsTheNewDepth() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let codec = BridgeSaveCodec.flac(bitDepth: .bits16)
                settings.app.handle.fakeSettings.answerFilenamePreview(
                    of: codec,
                    with: LibrarySessionSeed.fakeFilenamePattern(codec: codec)
                )
                try await settings.choose(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    .changeSettingsSaveBitDepth,
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, FLAC, \(codec)"
                        )
                    ],
                    window: sheet
                )
            }
        }
    }

    @Test("Choosing 192 kbps shows it in the Bitrate pop-up")
    func choosingBitrateShowsTheNewRate() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("MP3", in: settings)
                let codec = BridgeSaveCodec.mp3(bitrateKbps: 192)
                try await settings.choose(
                    "192 kbps",
                    in: "Bitrate",
                    .changeSettingsSaveBitrate,
                    calls: [
                        RecordedCall("replaceSavePreset", "mp3, MP3, \(codec)")
                    ],
                    window: sheet
                )
            }
        }
    }
}

/// The format editor's name field and its Done button.
extension SaveAsSettingsInteractionTests {
    @Test("Submitting a format name shows it in the list")
    func renamingAFormatShowsTheNewName() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                try await settings.interact(
                    .renameSettingsSaveFormat,
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, Car FLAC, \(codec)"
                        )
                    ]
                ) {
                    try settings.type("Car FLAC", into: field, in: sheet)
                    try HostedInput.keyDown(.return, in: sheet)
                } check: {
                    try settings.expectText("Car FLAC")
                }
            }
        }
    }

    @Test("A format name in use shows an error under Name and disables Done")
    func renamingToATakenNameShowsTheFieldError() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                try await settings.interact(
                    .refuseSettingsSaveFormatName,
                    calls: [
                        RecordedCall("replaceSavePreset", "flac, MP3, \(codec)")
                    ]
                ) {
                    try settings.type("MP3", into: field, in: sheet)
                    try HostedInput.keyDown(.return, in: sheet)
                } check: {
                    let nodes = try settings.nodes(in: sheet)
                    let name = try #require(
                        nodes.first { $0.role == kAXTextFieldRole }
                    )
                    let error = try #require(
                        nodes.first {
                            $0.textWords == "Another format has this name."
                        }
                    )
                    #expect(error.parent == name.parent)
                    #expect(error.y > name.y)
                    #expect(
                        try
                            !settings.control(
                                "Done",
                                role: kAXButtonRole,
                                in: sheet
                            )
                            .enabled
                    )
                    try settings.expectText("FLAC")
                }
            }
        }
    }

    @Test("A name refused after the editor closes shows on an alert")
    func aNameRefusedAfterDoneShowsOnAnAlert() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                settings.app.line.hold(call: "replaceSavePreset")
                try await settings.interact(
                    .leaving(.closeSaveFormatWhileRenaming),
                    calls: [
                        RecordedCall("replaceSavePreset", "flac, MP3, \(codec)")
                    ]
                ) {
                    try settings.type("MP3", into: field, in: sheet)
                    try HostedInput.keyDown(.return, in: sheet)
                    try await settings.settled("the name to be written") {
                        !settings.screen.calls("replaceSavePreset").isEmpty
                    }
                    try settings.click(
                        settings.control(
                            "Done",
                            role: kAXButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                    try await settings.settled("the editor to close") {
                        settings.window.attachedSheet == nil
                    }
                    #expect(
                        settings.app.line.handOnHeld(call: "replaceSavePreset"),
                        "Closing the editor ended the rename"
                    )
                } check: {
                    let alert = try #require(
                        settings.window.attachedSheet,
                        "The refused name showed no alert"
                    )
                    try settings.expectText(
                        "Another format has this\u{00a0}name.",
                        in: alert
                    )
                }
            }
        }
    }

    @Test("A name refused as the editor starts to close shows on an alert")
    func aNameRefusedAsTheEditorStartsToCloseShowsOnAnAlert() async throws {
        try await expectRefusalOnAnAlert(
            .closeSaveFormatAsTheNameIsRefused
        ) { settings, sheet in
            try settings.click(
                settings.control("Done", role: kAXButtonRole, in: sheet),
                in: sheet
            )
        }
    }

    @Test("A name refused as another window changes the page shows on an alert")
    func aNameRefusedAsThePageChangesShowsOnAnAlert() async throws {
        try await expectRefusalOnAnAlert(
            .openSettingsPageWhileRenaming
        ) { settings, _ in
            // As the main window's activity button opens a page.
            settings.navigation.open(.library) {}
        }
    }

    @Test("Done closes the format editor")
    func doneClosesTheEditor() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let done = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.closeSettingsSaveFormat) {
                    try settings.click(done, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }
}

extension SaveAsSettingsInteractionTests {
    @Test("Delete in the format menu asks which format to delete")
    func requestingDeletionNamesTheFormat() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let more = try firstFormatMenu(in: settings)
                try await settings.interact(.askToDeleteSettingsSaveFormat) {
                    try settings.click(more)
                    try OpenMenu.press("Delete…")
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Delete the FLAC format?",
                        in: sheet
                    )
                }
            }
        }
    }

    @Test(
        "Confirming deletion removes the format and uses the remaining extension"
    )
    func confirmingDeletionUpdatesFormatsAndThePreview() async throws {
        var mp3Pattern = twoFormats.saving.filenamePattern
        mp3Pattern.note = .preview(parts: [
            .trackTitle, .text(text: ".mp3"),
        ])
        try await SettingsInteractionWindow.open(
            .saveAs,
            seed: twoFormats,
            prepare: { app in
                app.handle.fakeSettings.answerFilenamePreview(
                    of: .mp3(bitrateKbps: 320),
                    with: mp3Pattern
                )
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.click(firstFormatMenu(in: settings))
                    try OpenMenu.press("Delete…")
                    try await settings.settled()
                    let sheet = try #require(settings.window.attachedSheet)
                    let delete = try settings.control(
                        "Delete",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    try await settings.interact(
                        .deleteSettingsSaveFormat,
                        calls: [RecordedCall("deleteSavePreset", "flac")]
                    ) {
                        try settings.click(delete, in: sheet)
                    } check: {
                        let nodes = try settings.nodes()
                        #expect(!nodes.contains { $0.textWords == "FLAC" })
                        try settings.expectText("MP3")
                        try settings.expectLabel(containing: ".mp3")
                    }
                }
            }
        )
    }

    /// Writes a taken name from the Save as pane's editor, and runs `close` in
    /// the turn of the main thread that hands the editor core's refusal, so
    /// the refusal arrives while the editor has started to close and its sheet
    /// is still on screen.
    private func expectRefusalOnAnAlert(
        _ interaction: LeavingInteraction,
        closing close:
            @escaping @MainActor (SettingsInteractionWindow, NSWindow) throws
            -> Void
    ) async throws {
        let answer = RenameAnswer()
        try await SettingsInteractionWindow.open(
            .saveAs,
            seed: twoFormats,
            outputs: answer.outputs(over:)
        ) { settings in
            try await settings.withKeyFocus {
                weak var editor: NSWindow?
                do {
                    let sheet = try await openFormat("FLAC", in: settings)
                    editor = sheet
                    let field = try #require(
                        settings.nodes(in: sheet)
                            .first { $0.role == kAXTextFieldRole }
                    )
                    let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                    // The sheet's environment has `answer`, so a strong
                    // capture would keep the sheet's window.
                    answer.beforeTheEditorTakesIt = { [weak sheet] in
                        let sheet = try #require(sheet)
                        try close(settings, sheet)
                        #expect(sheet.isVisible)
                    }
                    try await settings.interact(
                        .leaving(interaction),
                        calls: [
                            RecordedCall(
                                "replaceSavePreset",
                                "flac, MP3, \(codec)"
                            )
                        ]
                    ) {
                        try settings.type("MP3", into: field, in: sheet)
                        try HostedInput.keyDown(.return, in: sheet)
                        try await settings.settled("an alert after the editor")
                        {
                            settings.window.attachedSheet.map { $0 !== sheet }
                                == true
                        }
                    } check: {
                        let alert = try #require(
                            settings.window.attachedSheet,
                            "The refused name showed no alert"
                        )
                        try settings.expectText(
                            "Another format has this\u{00a0}name.",
                            in: alert
                        )
                    }
                }
                try await Wait.untilIdle(
                    before: ContinuousClock.now.advanced(by: .seconds(5)),
                    file: #filePath,
                    line: #line
                ) { editor == nil }
            }
        }
    }

    private func firstFormatMenu(in settings: SettingsInteractionWindow) throws
        -> AccessibilityTree.Node
    {
        let menus = try settings.nodes()
            .filter {
                $0.role == kAXPopUpButtonRole && $0.controlName == "More"
            }
        return try #require(menus.min { $0.y < $1.y })
    }

    private var twoFormats: LibrarySessionSeed {
        var saving = LibrarySessionSeed.fake.saving
        saving.filenamePattern = BridgeSaveFilenamePattern(
            pieces: [.value(value: .title)],
            note: .preview(parts: [.trackTitle, .text(text: ".flac")]),
            addValues: [
                .trackNumber, .artist, .album, .albumYear, .releaseYear,
                .discNumber, .trackTotal,
            ]
        )
        saving.folderPattern = BridgeSaveFolderPattern(
            pieces: [.value(value: .album)],
            note: .preview(parts: [.albumTitle]),
            addValues: [
                .artist, .albumYear, .releaseYear, .label, .catalogNumber,
            ]
        )
        saving.savePresets.append(
            BridgeSavePreset(
                id: "mp3",
                name: "MP3",
                codec: .mp3(bitrateKbps: 320)
            )
        )
        saving.canDeleteSavePreset = true
        return LibrarySessionSeed(
            uploadsPaused: false,
            saving: saving,
            recordedStorage: LibrarySessionSeed.fake.recordedStorage
        )
    }

    private func formatLabel(
        _ name: String,
        in settings: SettingsInteractionWindow
    )
        throws -> AccessibilityTree.Node
    {
        try #require(settings.nodes().first { $0.textWords == name })
    }

    private func openFormat(
        _ name: String,
        in settings: SettingsInteractionWindow
    ) async throws -> NSWindow {
        try settings.click(formatLabel(name, in: settings))
        try await settings.settled()
        return try #require(settings.window.attachedSheet)
    }
}

/// Runs `beforeTheEditorTakesIt` once core answers a rename of a format, in
/// the turn of the main thread that hands the editor the answer.
@MainActor
private final class RenameAnswer {
    var beforeTheEditorTakesIt: (@MainActor () throws -> Void)?

    /// The outputs of `app`'s core, with a step before the editor takes a
    /// rename's answer.
    func outputs(over app: FakeApp) -> Outputs {
        let core = Outputs(
            handle: app.handle,
            unanswered: app.line.unanswered
        )
        return Outputs(
            subscribeSavePreset: core.subscribeSavePreset,
            replaceSavePreset: { @MainActor preset in
                let written = try await core.replaceSavePreset(preset)
                try self.beforeTheEditorTakesIt?()
                return written
            }
        )
    }
}
