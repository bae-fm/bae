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
                        .saveFormat(.add),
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
                    .saveFormat(.open),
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
                    .saveFormat(.changeCodec),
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

    @Test("A name typed before a codec is chosen is stored first")
    func choosingACodecStoresTheTypedNameFirst() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let flac = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                answerWav(named: "Car FLAC", in: settings)
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodecStoringName),
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, Car FLAC, \(flac)"
                        ),
                        RecordedCall(
                            "changeSavePresetFormat",
                            "flac, \(BridgeSaveFormat.wav), \(Outputs.zeroDigit)"
                        ),
                    ],
                    window: sheet
                ) {
                    _ = try settings.screen.textField(
                        showing: "Car FLAC",
                        in: sheet
                    )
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
                    .saveFormat(.changeBitDepth),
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
                    .saveFormat(.changeBitrate),
                    calls: [
                        RecordedCall("replaceSavePreset", "mp3, MP3, \(codec)")
                    ],
                    window: sheet
                )
            }
        }
    }
}

/// The pop-ups of the format editor.
extension SaveAsSettingsInteractionTests {
    @Test("Choosing the chosen format again writes nothing")
    func choosingTheChosenFormatAgainWritesNothing() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                try await settings.choose(
                    "FLAC",
                    in: "Format",
                    .saveFormat(.keepCodec),
                    window: sheet
                )
            }
        }
    }

    @Test("Choosing the chosen bitrate again writes nothing")
    func choosingTheChosenRateAgainWritesNothing() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("MP3", in: settings)
                try await settings.choose(
                    "320 kbps",
                    in: "Bitrate",
                    .saveFormat(.keepBitrate),
                    window: sheet
                )
            }
        }
    }

    @Test("The editor of a WAV format has a bit depth")
    func theWavEditorHasABitDepth() async throws {
        try await expectEditor(
            of: "WAV",
            has: "Bit depth",
            showing: BridgeSaveBitDepth.sameAsSource.label
        )
    }

    @Test("The editor of an AIFF format has a bit depth")
    func theAiffEditorHasABitDepth() async throws {
        try await expectEditor(
            of: "AIFF",
            has: "Bit depth",
            showing: BridgeSaveBitDepth.sameAsSource.label
        )
    }

    @Test("The editor of an MP3 format has a bitrate")
    func theMp3EditorHasABitrate() async throws {
        try await expectEditor(of: "MP3", has: "Bitrate", showing: "320 kbps")
    }

    @Test("The editor of an AAC format has a bitrate")
    func theAacEditorHasABitrate() async throws {
        try await expectEditor(of: "AAC", has: "Bitrate", showing: "256 kbps")
    }

    @Test("The editor of an Opus format has a bitrate")
    func theOpusEditorHasABitrate() async throws {
        try await expectEditor(of: "Opus", has: "Bitrate", showing: "192 kbps")
    }

    /// Opens the editor of the format named `format`, one of each codec's, and
    /// expects its `popUp` to show `value`.
    private func expectEditor(
        of format: String,
        has popUp: String,
        showing value: String
    ) async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: everyFormat) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat(format, in: settings)
                try settings.expectChoice(format, in: "Format", of: sheet)
                try settings.expectChoice(value, in: popUp, of: sheet)
            }
        }
    }
}

/// The format editor's name field and its Done button.
extension SaveAsSettingsInteractionTests {
    @Test("Leaving a format's name field with Done writes the name")
    func leavingTheNameFieldWritesTheName() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                let done = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                try await settings.interact(
                    .saveFormat(.leaveName),
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, Car FLAC, \(codec)"
                        )
                    ]
                ) {
                    try settings.click(done, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    try settings.expectText("Car FLAC")
                }
            }
        }
    }

    @Test("A failed rename keeps the typed name, and Return sends it again")
    func aFailedRenameKeepsTheTypedNameAndCanBeSentAgain() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let fake = settings.app.handle.fakeSettings
                fake.presetWriteError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "The disk is full"
                    )
                }
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                let write = RecordedCall(
                    "replaceSavePreset",
                    "flac, Car FLAC, \(codec)"
                )
                try await settings.interact(
                    .saveFormat(.failRename),
                    calls: [write]
                ) {
                    try HostedInput.keyDown(.return, in: sheet)
                } check: {
                    try #require(
                        sheet.attachedSheet != nil,
                        "The failed rename showed no alert"
                    )
                    _ = try settings.screen.textField(
                        showing: "Car FLAC",
                        in: sheet
                    )
                }

                fake.presetWriteError.change { $0 = nil }
                let alert = try #require(sheet.attachedSheet)
                try settings.screen.press(
                    settings.screen.listedControl(named: "OK", in: alert)
                )
                try await settings.settled("the alert to close") {
                    sheet.attachedSheet == nil
                }
                try HostedInput.keyDown(.return, in: sheet)
                try await settings.settled("the name to be sent again") {
                    settings.screen.calls("replaceSavePreset").count == 2
                }
                #expect(sheet.attachedSheet == nil)
                try settings.expectText("Car FLAC")
            }
        }
    }

    @Test("A rename that fails as the editor closes is sent once")
    func aRenameThatFailsAsTheEditorClosesIsSentOnce() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                settings.app.handle.fakeSettings.presetWriteError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "The disk is full"
                    )
                }
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                let done = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
                let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                try await settings.interact(
                    .saveFormat(.leaveName),
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, Car FLAC, \(codec)"
                        )
                    ]
                ) {
                    try settings.click(done, in: sheet)
                } check: {
                    try #require(
                        settings.window.attachedSheet != nil,
                        "The failed rename showed no alert"
                    )
                }
                try await settings.screen.closeAlert(
                    saying: "The disk is full"
                )
                try await settings.settled()
                #expect(settings.screen.calls("replaceSavePreset").count == 1)
                #expect(settings.window.attachedSheet == nil)
            }
        }
    }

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
                    .saveFormat(.rename),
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
                    .saveFormat(.refuseName),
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

    @Test("A refused name stays in its field as the codec changes")
    func aRefusedNameStaysAsTheCodecChanges() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                let flac = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
                answerWav(named: "WAV", in: settings)
                try settings.type("MP3", into: field, in: sheet)
                try await settings.settled()
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodecRefusingName),
                    calls: [
                        RecordedCall(
                            "replaceSavePreset",
                            "flac, MP3, \(flac)"
                        ),
                        RecordedCall(
                            "changeSavePresetFormat",
                            "flac, \(BridgeSaveFormat.wav), \(Outputs.zeroDigit)"
                        ),
                    ],
                    window: sheet
                ) {
                    _ = try settings.screen.textField(
                        showing: "MP3",
                        in: sheet
                    )
                    try settings.expectText(
                        "Another format has this name.",
                        in: sheet
                    )
                    #expect(
                        try
                            !settings.control(
                                "Done",
                                role: kAXButtonRole,
                                in: sheet
                            )
                            .enabled
                    )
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
                try await settings.interact(.saveFormat(.close)) {
                    try settings.click(done, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }
}

extension SaveAsSettingsInteractionTests {
    @Test("Delete is off in the menu of the only format")
    func theOnlyFormatCannotBeDeleted() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                try settings.click(firstFormatMenu(in: settings))
                try await settings.settled()
                let delete = try #require(OpenMenu.line("Delete…"))
                #expect(!delete.isAccessibilityEnabled())
                try HostedInput.keyDown(.escape, in: settings.window)
            }
        }
    }

    @Test("Delete in the format menu asks which format to delete")
    func requestingDeletionNamesTheFormat() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let more = try firstFormatMenu(in: settings)
                try await settings.interact(.saveFormat(.askToDelete)) {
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
                        .saveFormat(.delete),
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

    var twoFormats: LibrarySessionSeed {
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

    /// A format of each codec, each named after its codec.
    private var everyFormat: LibrarySessionSeed {
        var saving = LibrarySessionSeed.fake.saving
        let lossless = BridgeSaveBitDepth.sameAsSource
        saving.savePresets += [
            BridgeSavePreset(
                id: "wav",
                name: "WAV",
                codec: .wav(bitDepth: lossless)
            ),
            BridgeSavePreset(
                id: "aiff",
                name: "AIFF",
                codec: .aiff(bitDepth: lossless)
            ),
            BridgeSavePreset(
                id: "mp3",
                name: "MP3",
                codec: .mp3(bitrateKbps: 320)
            ),
            BridgeSavePreset(
                id: "aac",
                name: "AAC",
                codec: .aac(bitrateKbps: 256)
            ),
            BridgeSavePreset(
                id: "opus",
                name: "Opus",
                codec: .opusOgg(bitrateKbps: 192)
            ),
        ]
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

    func openFormat(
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
