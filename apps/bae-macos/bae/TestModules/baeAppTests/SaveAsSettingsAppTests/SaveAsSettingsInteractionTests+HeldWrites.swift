import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import MacServices
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the person does in the format editor while a write of theirs runs, and
/// after it returns.
extension SaveAsSettingsInteractionTests {
    @Test("Choosing the first format again while its change runs writes it")
    func choosingTheFirstFormatAgainWhileItsChangeRunsWritesIt() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let fake = settings.app.handle.fakeSettings
                let depth = BridgeSaveBitDepth.sameAsSource
                for (format, name, codec) in [
                    (
                        BridgeSaveFormat.wav, "WAV",
                        BridgeSaveCodec.wav(bitDepth: depth)
                    ),
                    (.flac, "FLAC", .flac(bitDepth: depth)),
                ] {
                    fake.answerFormatChange(
                        of: "flac",
                        to: format,
                        with: BridgeSavePreset(
                            id: "flac",
                            name: name,
                            codec: codec
                        )
                    )
                    fake.answerFilenamePreview(
                        of: codec,
                        with: LibrarySessionSeed.fakeFilenamePattern(
                            codec: codec
                        )
                    )
                }
                settings.app.line.hold(call: "changeSavePresetFormat")
                // The second change waits for the first.
                for (name, calls) in [("WAV", [wavCall]), ("FLAC", [])] {
                    try await settings.choose(
                        name,
                        in: "Format",
                        .saveFormat(.changeCodec),
                        calls: calls,
                        window: sheet
                    )
                }
                try await handOnInOrder(
                    ["changeSavePresetFormat", "changeSavePresetFormat"],
                    in: settings
                )
                try settings.expectChoice("FLAC", in: "Format", of: sheet)
            }
        }
    }

    @Test("Choosing the first bitrate again while its change runs writes it")
    func choosingTheFirstRateAgainWhileItsChangeRunsWritesIt() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("MP3", in: settings)
                settings.app.line.hold(call: "changeSavePresetQuality")
                // The second change waits for the first.
                for (kbps, calls) in [
                    (192, [bitrateCall("mp3", 192)]), (320, []),
                ] {
                    try await settings.choose(
                        "\(kbps) kbps",
                        in: "Bitrate",
                        .saveFormat(.changeBitrate),
                        calls: calls,
                        window: sheet
                    )
                }
                try await handOnInOrder(
                    ["changeSavePresetQuality", "changeSavePresetQuality"],
                    in: settings
                )
                try settings.expectChoice("320 kbps", in: "Bitrate", of: sheet)
            }
        }
    }

    @Test("A name typed back while a rename runs is written")
    func aNameTypedBackWhileARenameRunsIsWritten() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await renameThereAndBack(in: settings)
                try await handOnTheNewerRename(of: sheet, in: settings)
            }
        }
    }

    @Test("A taken name typed while a rename runs stays in its field")
    func aTakenNameTypedWhileARenameRunsStaysInItsField() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                for name in ["Car FLAC", "MP3"] {
                    try await type(name, into: sheet, in: settings)
                    try await pressReturn(
                        on: name,
                        calls: [renameCall(name)],
                        of: sheet,
                        in: settings
                    )
                }

                // The newer name cancels the older one, and core refuses it.
                #expect(
                    settings.app.line.handOnHeld(call: "renameSavePreset")
                )
                try await settings.settled()
                settings.app.line.release(call: "renameSavePreset")

                _ = try settings.screen.textField(showing: "MP3", in: sheet)
                try settings.expectText(
                    "Another format has this name.",
                    in: sheet
                )
            }
        }
    }

    @Test("A name sent while a rename runs is written after the window closes")
    func aNameSentWhileARenameRunsIsWrittenAfterTheWindowCloses()
        async throws
    {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                for name in ["Car FLAC", "Car"] {
                    try await type(name, into: sheet, in: settings)
                    try await pressReturn(
                        on: name,
                        calls: [renameCall(name)],
                        of: sheet,
                        in: settings
                    )
                }

                // The sheet covers the title bar's close button, so the window
                // closes as the desktop closes it.
                settings.window.close()
                #expect(
                    settings.app.line.handOnHeld(call: "renameSavePreset")
                )
                // A closed window has nothing to settle, so the test waits on
                // what core stores.
                try await Wait.until {
                    settings.app.handle.fakeSettings.storedPreset("flac")?.name
                        == "Car"
                }
                settings.app.line.release(call: "renameSavePreset")
            }
        }
    }

    @Test("A read of the older name leaves the typed name in its field")
    func aReadOfTheOlderNameLeavesTheTypedNameInItsField() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await renameThereAndBack(in: settings)
                try settings.app.handle.fakeSettings.storePreset(
                    BridgeSavePreset(
                        id: "flac",
                        name: "Car FLAC",
                        codec: .flac(bitDepth: .sameAsSource)
                    )
                )
                try await settings.settled()
                // The pane's row shows that the read has arrived.
                try settings.expectText("Car FLAC")
                try await settings.interact(.saveFormat(.rename), calls: []) {
                    try HostedInput.keyDown(.return, in: sheet)
                } check: {
                    _ = try settings.screen.textField(
                        showing: "FLAC",
                        in: sheet
                    )
                }
                try await handOnTheNewerRename(of: sheet, in: settings)
            }
        }
    }

    @Test("A codec chosen while a rename runs waits for it")
    func aCodecChosenWhileARenameRunsWaitsForIt() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                answerWav(named: "Car FLAC", in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                try await pressReturn(
                    on: "Car FLAC",
                    calls: [renameCall("Car FLAC")],
                    of: sheet,
                    in: settings
                )
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    window: sheet
                )
                #expect(
                    settings.screen.calls("changeSavePresetFormat").isEmpty
                )
                #expect(
                    settings.app.line.handOnHeld(call: "renameSavePreset")
                )
                try await settings.settled("the codec to change") {
                    settings.screen.calls("changeSavePresetFormat").count == 1
                }
                settings.app.line.release(call: "renameSavePreset")
                try settings.expectChoice("WAV", in: "Format", of: sheet)
                _ = try settings.screen.textField(
                    showing: "Car FLAC",
                    in: sheet
                )
            }
        }
    }

    @Test("Return sends a name again once its write has returned")
    func returnSendsANameAgainOnceItsWriteReturned() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerWav(named: "WAV", in: settings)
                for name in ["Car FLAC", "FLAC"] {
                    try await type(name, into: sheet, in: settings)
                    try await pressReturn(
                        on: name,
                        calls: [renameCall(name)],
                        of: sheet,
                        in: settings
                    )
                }
                // A name still as it was made follows the format.
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    calls: [wavCall],
                    window: sheet
                )
                _ = try settings.screen.textField(showing: "WAV", in: sheet)
                try await type("FLAC", into: sheet, in: settings)
                try await pressReturn(
                    on: "FLAC",
                    calls: [renameCall("FLAC")],
                    of: sheet,
                    in: settings
                )
            }
        }
    }

    @Test("A bit depth chosen while a rename waits keeps both")
    func aBitDepthChosenWhileARenameWaitsKeepsBoth() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerPreview(of: .flac(bitDepth: .bits16), in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                settings.app.line.hold(call: "changeSavePresetQuality")
                try await type("Car FLAC", into: sheet, in: settings)
                try await pressReturn(
                    on: "Car FLAC",
                    calls: [renameCall("Car FLAC")],
                    of: sheet,
                    in: settings
                )
                try await settings.choose(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    .saveFormat(.changeBitDepth),
                    window: sheet
                )
                try await handOnInOrder(
                    ["renameSavePreset", "changeSavePresetQuality"],
                    in: settings
                )
                try expectStored(
                    "Car FLAC",
                    .flac(bitDepth: .bits16),
                    of: sheet,
                    in: settings
                )
            }
        }
    }

    @Test("A name typed while a bit depth waits keeps both")
    func aNameTypedWhileABitDepthWaitsKeepsBoth() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerPreview(of: .flac(bitDepth: .bits16), in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                settings.app.line.hold(call: "changeSavePresetQuality")
                try await settings.choose(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    .saveFormat(.changeBitDepth),
                    calls: [sixteenBitsCall],
                    window: sheet
                )
                try await type("Car FLAC", into: sheet, in: settings)
                try await pressReturn(
                    on: "Car FLAC",
                    calls: [],
                    of: sheet,
                    in: settings
                )
                try await handOnInOrder(
                    ["changeSavePresetQuality", "renameSavePreset"],
                    in: settings
                )
                try expectStored(
                    "Car FLAC",
                    .flac(bitDepth: .bits16),
                    of: sheet,
                    in: settings
                )
            }
        }
    }

    @Test("A name typed while a codec waits keeps both")
    func aNameTypedWhileACodecWaitsKeepsBoth() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerWav(named: "WAV", in: settings)
                settings.app.line.hold(call: "changeSavePresetFormat")
                settings.app.line.hold(call: "renameSavePreset")
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    calls: [wavCall],
                    window: sheet
                )
                try await type("Car", into: sheet, in: settings)
                try await pressReturn(
                    on: "Car",
                    calls: [],
                    of: sheet,
                    in: settings
                )
                try await handOnInOrder(
                    ["changeSavePresetFormat", "renameSavePreset"],
                    in: settings
                )
                try expectStored(
                    "Car",
                    .wav(bitDepth: .sameAsSource),
                    of: sheet,
                    in: settings
                )
            }
        }
    }

    @Test("A codec chosen while a bit depth waits keeps both")
    func aCodecChosenWhileABitDepthWaitsKeepsBoth() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerPreview(of: .flac(bitDepth: .bits16), in: settings)
                answerWav(named: "WAV", bitDepth: .bits16, in: settings)
                settings.app.line.hold(call: "changeSavePresetQuality")
                try await settings.choose(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    .saveFormat(.changeBitDepth),
                    calls: [sixteenBitsCall],
                    window: sheet
                )
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    window: sheet
                )
                #expect(
                    settings.screen.calls("changeSavePresetFormat").isEmpty
                )
                try await handOnInOrder(
                    ["changeSavePresetQuality"],
                    in: settings
                )
                try expectStored(
                    "WAV",
                    .wav(bitDepth: .bits16),
                    of: sheet,
                    in: settings
                )
            }
        }
    }

    @Test("A quality chosen while a format waits keeps the format")
    func aQualityChosenWhileAFormatWaitsKeepsTheFormat() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("MP3", in: settings)
                answerAac(in: settings)
                settings.app.line.hold(call: "changeSavePresetFormat")
                try await settings.choose(
                    "AAC",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    calls: [aacCall],
                    window: sheet
                )
                try await pressHeldBitrate(of: sheet, in: settings)
                try await handOnInOrder(
                    ["changeSavePresetFormat"],
                    in: settings
                )
                try await settings.choose(
                    "256 kbps",
                    in: "Bitrate",
                    .saveFormat(.changeBitrate),
                    calls: [bitrateCall("mp3", 256)],
                    window: sheet
                )
                try settings.expectChoice("AAC", in: "Format", of: sheet)
            }
        }
    }

    @Test("A format picked back while it waits holds the quality")
    func aFormatPickedBackWhileItWaitsHoldsTheQuality() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("MP3", in: settings)
                answerAac(in: settings)
                settings.app.handle.fakeSettings.answerFormatChange(
                    of: "mp3",
                    to: .mp3,
                    with: BridgeSavePreset(
                        id: "mp3",
                        name: "MP3",
                        codec: .mp3(bitrateKbps: 320)
                    )
                )
                settings.app.line.hold(call: "changeSavePresetFormat")
                // The second change waits for the first.
                for (name, calls) in [("AAC", [aacCall]), ("MP3", [])] {
                    try await settings.choose(
                        name,
                        in: "Format",
                        .saveFormat(.changeCodec),
                        calls: calls,
                        window: sheet
                    )
                }
                try await pressHeldBitrate(of: sheet, in: settings)
                try await handOnInOrder(
                    ["changeSavePresetFormat", "changeSavePresetFormat"],
                    in: settings
                )
                try settings.expectChoice("MP3", in: "Format", of: sheet)
                try settings.expectChoice("320 kbps", in: "Bitrate", of: sheet)
            }
        }
    }

    /// Answers a change of the MP3 format to AAC.
    private func answerAac(in settings: SettingsInteractionWindow) {
        settings.app.handle.fakeSettings.answerFormatChange(
            of: "mp3",
            to: .aac,
            with: BridgeSavePreset(
                id: "mp3",
                name: "AAC",
                codec: .aac(bitrateKbps: 320)
            )
        )
    }

    /// The call that switches the MP3 format to AAC.
    private var aacCall: RecordedCall {
        RecordedCall(
            "changeSavePresetFormat",
            "mp3, \(BridgeSaveFormat.aac), \(Outputs.zeroDigit)"
        )
    }

    /// Presses the Bitrate pop-up of `sheet` while a format is written, which
    /// opens no menu.
    private func pressHeldBitrate(
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        let popUp = try settings.control(
            "Bitrate",
            role: kAXPopUpButtonRole,
            in: sheet
        )
        try await settings.interact(.saveFormat(.changeBitrate), calls: []) {
            try settings.click(popUp, in: sheet)
        } check: {
            #expect(OpenMenu.lines() == nil)
        }
    }

    @Test("A failed name stays as the codec changes")
    func aFailedNameStaysAsTheCodecChanges() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerWav(named: "WAV", in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                try await type("Car FLAC", into: sheet, in: settings)
                try await pressReturn(
                    on: "Car FLAC",
                    calls: [renameCall("Car FLAC")],
                    of: sheet,
                    in: settings
                )
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodec),
                    window: sheet
                )
                failNameWrites(in: settings)
                try await handOnInOrder(["renameSavePreset"], in: settings)
                try #require(
                    sheet.attachedSheet != nil,
                    "The failed rename showed no alert"
                )
                #expect(
                    settings.screen.calls("changeSavePresetFormat").count == 1
                )
                try settings.expectChoice("WAV", in: "Format", of: sheet)
                _ = try settings.screen.textField(
                    showing: "Car FLAC",
                    in: sheet
                )
            }
        }
    }

    @Test("Choosing a codec sends a failed name again")
    func choosingACodecSendsAFailedNameAgain() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerWav(named: "Car FLAC", in: settings)
                failNameWrites(in: settings)
                try await type("Car FLAC", into: sheet, in: settings)
                // Leaving the field sends the name, and the field has no
                // focus to lose again: the choice of a codec alone sends it.
                #expect(sheet.makeFirstResponder(nil))
                try await settings.settled("the name's write to fail") {
                    sheet.attachedSheet != nil
                }
                settings.app.handle.fakeSettings.presetWriteError.change {
                    $0 = nil
                }
                try await settings.screen.closeAlert(saying: "The disk is full")
                try await settings.choose(
                    "WAV",
                    in: "Format",
                    .saveFormat(.changeCodecStoringName),
                    calls: [renameCall("Car FLAC"), wavCall],
                    window: sheet
                )
                _ = try settings.screen.textField(
                    showing: "Car FLAC",
                    in: sheet
                )
            }
        }
    }

    /// Makes each write of a format's name fail.
    func failNameWrites(in settings: SettingsInteractionWindow) {
        settings.app.handle.fakeSettings.presetWriteError.change {
            $0 = .Diagnostic(category: .config, detail: "The disk is full")
        }
    }

    /// Answers a change of the FLAC format to WAV, after which it has `name`
    /// and `bitDepth`.
    func answerWav(
        named name: String,
        bitDepth: BridgeSaveBitDepth = .sameAsSource,
        in settings: SettingsInteractionWindow
    ) {
        let wav = BridgeSaveCodec.wav(bitDepth: bitDepth)
        settings.app.handle.fakeSettings.answerFormatChange(
            of: "flac",
            to: .wav,
            with: BridgeSavePreset(id: "flac", name: name, codec: wav)
        )
        answerPreview(of: wav, in: settings)
    }

    /// Answers the pane's file name preview for `codec`.
    func answerPreview(
        of codec: BridgeSaveCodec,
        in settings: SettingsInteractionWindow
    ) {
        settings.app.handle.fakeSettings.answerFilenamePreview(
            of: codec,
            with: LibrarySessionSeed.fakeFilenamePattern(codec: codec)
        )
    }

    /// The call that sends `name` as the FLAC format's name.
    func renameCall(_ name: String) -> RecordedCall {
        RecordedCall("renameSavePreset", "flac, \(name)")
    }

    /// The call that sends 16 bits as the FLAC format's bit depth.
    var sixteenBitsCall: RecordedCall {
        let quality = BridgeSaveQuality.bitDepth(bitDepth: .bits16)
        return RecordedCall("changeSavePresetQuality", "flac, \(quality)")
    }

    /// The call that sends `kbps` as the bitrate of the format `id`.
    func bitrateCall(_ id: String, _ kbps: UInt32) -> RecordedCall {
        let quality = BridgeSaveQuality.bitrateKbps(bitrateKbps: kbps)
        return RecordedCall("changeSavePresetQuality", "\(id), \(quality)")
    }

    /// The call that switches the FLAC format to WAV.
    var wavCall: RecordedCall {
        RecordedCall(
            "changeSavePresetFormat",
            "flac, \(BridgeSaveFormat.wav), \(Outputs.zeroDigit)"
        )
    }

    /// Presses Return in the FLAC format's sheet, whose field has `name`,
    /// which makes `calls`.
    func pressReturn(
        on name: String,
        calls: [RecordedCall],
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        try await settings.interact(.saveFormat(.rename), calls: calls) {
            try HostedInput.keyDown(.return, in: sheet)
        } check: {
            _ = try settings.screen.textField(showing: name, in: sheet)
        }
    }

    /// Types `name` over the name field of `sheet`.
    func type(
        _ name: String,
        into sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        let field = try #require(
            settings.nodes(in: sheet).first { $0.role == kAXTextFieldRole }
        )
        try settings.type(name, into: field, in: sheet)
        try await settings.settled()
    }

    /// Expects `sheet` and the stored FLAC format to have `name` and `codec`.
    private func expectStored(
        _ name: String,
        _ codec: BridgeSaveCodec,
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) throws {
        #expect(
            settings.app.handle.fakeSettings.storedPreset("flac")
                == BridgeSavePreset(id: "flac", name: name, codec: codec)
        )
        _ = try settings.screen.textField(showing: name, in: sheet)
        try settings.expectChoice(codec.format.label, in: "Format", of: sheet)
        try settings.expectChoice(
            try #require(codec.bitDepth).label,
            in: "Bit depth",
            of: sheet
        )
        try settings.expectText(name)
    }

    /// Opens the FLAC format's sheet and, with its renames held, sends
    /// "Car FLAC" and then "FLAC". Returns the sheet.
    private func renameThereAndBack(
        in settings: SettingsInteractionWindow
    ) async throws -> NSWindow {
        let sheet = try await openFormat("FLAC", in: settings)
        let field = try #require(
            settings.nodes(in: sheet).first { $0.role == kAXTextFieldRole }
        )
        settings.app.line.hold(call: "renameSavePreset")
        for name in ["Car FLAC", "FLAC"] {
            try settings.type(name, into: field, in: sheet)
            try await settings.settled()
            try await pressReturn(
                on: name,
                calls: [renameCall(name)],
                of: sheet,
                in: settings
            )
        }
        return sheet
    }

    /// The editor cancels the older rename as it sends the newer one, which
    /// leaves the newer one alone to hand on.
    private func handOnTheNewerRename(
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        #expect(settings.app.line.handOnHeld(call: "renameSavePreset"))
        try await settings.settled()
        #expect(!settings.app.line.handOnHeld(call: "renameSavePreset"))
        settings.app.line.release(call: "renameSavePreset")
        _ = try settings.screen.textField(showing: "FLAC", in: sheet)
        try settings.expectText("FLAC")
    }

    /// Hands on a held call of each of `names` in their order, as core takes
    /// the writes.
    func handOnInOrder(
        _ names: [String],
        in settings: SettingsInteractionWindow
    ) async throws {
        for name in names {
            #expect(settings.app.line.handOnHeld(call: name))
            try await settings.settled()
        }
        for name in names {
            settings.app.line.release(call: name)
        }
    }
}
