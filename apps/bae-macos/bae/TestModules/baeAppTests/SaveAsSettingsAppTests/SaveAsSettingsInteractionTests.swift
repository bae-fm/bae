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
                app.host.newFormat.change { $0 = preset }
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
                            RecordedCall(
                                "newSavePreset",
                                "\(LibrarySessionSeed.fake.saving.savePresets), 0"
                            ),
                            RecordedCall(
                                "addSavePreset",
                                "\(preset.id), \(preset.name), \(preset.codec)"
                            ),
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

    /// The rename here answers in the turn of the main thread that presses
    /// Done, so the refusal arrives while the editor has started to close
    /// and its sheet is still on screen.
    @Test(
        "A name refused as the editor starts to close shows on an alert",
        AppHost.foreground
    )
    func aNameRefusedAsTheEditorStartsToCloseShowsOnAnAlert() async throws {
        let uiStore = UiStore()
        let hosted = HostedEditor()
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let editor = FormatEditorOnASheet { _ in
            let sheet = try #require(hosted.sheet)
            try HostedInput.keyDown(.return, in: sheet)
            #expect(sheet.isVisible)
            answer.yield()
            return .nameTaken
        }
        try await AppHostedWindow.with(
            editor.environment(uiStore),
            in: .stores,
            size: NSSize(width: 690, height: 600)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            // Swift Testing drains no autorelease pool, which would keep
            // the window past its test.
            try autoreleasepool {
                let sheet = try #require(window.attachedSheet)
                hosted.sheet = sheet
                let content = try #require(sheet.contentView)
                let fields = SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? NSTextField }
                let field = try #require(fields.first { $0.isEditable })
                #expect(sheet.makeFirstResponder(field))
                let typing = try #require(field.currentEditor() as? NSTextView)
                typing.insertText(
                    "MP3",
                    replacementRange: NSRange(
                        location: 0,
                        length: typing.string.utf16.count
                    )
                )
                // Leaving the field stores the name.
                sheet.makeFirstResponder(nil)
            }
            var answered = answers.makeAsyncIterator()
            await answered.next()
            #expect(uiStore.lastError?.line == "Another format has this name.")
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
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

/// The sheet a test's rename presses Done in.
@MainActor
private final class HostedEditor {
    weak var sheet: NSWindow?
}

/// The format editor on a sheet, presented as the Save As pane presents it.
private struct FormatEditorOnASheet: View {
    let rename:
        @MainActor (BridgeSavePreset) async throws -> BridgeSavePresetWrite

    @State
    private var isPresented = true

    var body: some View {
        Color.clear
            .sheet(isPresented: $isPresented) {
                SavePresetEditor(
                    preset: BridgeSavePreset(
                        id: "flac",
                        name: "FLAC",
                        codec: .flac(bitDepth: .sameAsSource)
                    ),
                    isPresented: { isPresented },
                    changeFormat: { _ in },
                    update: { _ in },
                    rename: rename
                )
            }
    }
}
