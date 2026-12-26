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
                for (name, format) in [
                    ("WAV", BridgeSaveFormat.wav), ("FLAC", .flac),
                ] {
                    try await settings.choose(
                        name,
                        in: "Format",
                        .saveFormat(.changeCodec),
                        calls: [
                            RecordedCall(
                                "changeSavePresetFormat",
                                "flac, \(format), \(Outputs.zeroDigit)"
                            )
                        ],
                        window: sheet
                    )
                }
                try await handOnInOrder("changeSavePresetFormat", in: settings)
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
                settings.app.line.hold(call: "replaceSavePreset")
                for kbps: UInt32 in [192, 320] {
                    let codec = BridgeSaveCodec.mp3(bitrateKbps: kbps)
                    try await settings.choose(
                        "\(kbps) kbps",
                        in: "Bitrate",
                        .saveFormat(.changeBitrate),
                        calls: [
                            RecordedCall(
                                "replaceSavePreset",
                                "mp3, MP3, \(codec)"
                            )
                        ],
                        window: sheet
                    )
                }
                try await handOnInOrder("replaceSavePreset", in: settings)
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
                settings.app.line.hold(call: "replaceSavePreset")
                try settings.type("Car FLAC", into: field, in: sheet)
                try await settings.settled()
                try await pressReturn(
                    sending: "Car FLAC",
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
                    settings.app.line.handOnHeld(call: "replaceSavePreset")
                )
                try await settings.settled("the codec to change") {
                    settings.screen.calls("changeSavePresetFormat").count == 1
                }
                settings.app.line.release(call: "replaceSavePreset")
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
        let renames = UnstoredRenames()
        try await SettingsInteractionWindow.open(
            .saveAs,
            outputs: renames.outputs(over:)
        ) { settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                let field = try #require(
                    settings.nodes(in: sheet)
                        .first { $0.role == kAXTextFieldRole }
                )
                try settings.type("Car FLAC", into: field, in: sheet)
                for count in 1...2 {
                    try await settings.settled()
                    try HostedInput.keyDown(.return, in: sheet)
                    try await settings.settled("the name to be sent") {
                        renames.names.count == count
                    }
                }
                #expect(renames.names == ["Car FLAC", "Car FLAC"])
            }
        }
    }

    /// Answers a change of the FLAC format to WAV, after which it has `name`.
    func answerWav(named name: String, in settings: SettingsInteractionWindow) {
        let wav = BridgeSaveCodec.wav(bitDepth: .sameAsSource)
        let fake = settings.app.handle.fakeSettings
        fake.answerFormatChange(
            of: "flac",
            to: .wav,
            with: BridgeSavePreset(id: "flac", name: name, codec: wav)
        )
        fake.answerFilenamePreview(
            of: wav,
            with: LibrarySessionSeed.fakeFilenamePattern(codec: wav)
        )
    }

    /// Presses Return in the FLAC format's sheet, whose field has `name`,
    /// which sends it.
    private func pressReturn(
        sending name: String,
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        let codec = BridgeSaveCodec.flac(bitDepth: .sameAsSource)
        try await settings.interact(
            .saveFormat(.rename),
            calls: [
                RecordedCall("replaceSavePreset", "flac, \(name), \(codec)")
            ]
        ) {
            try HostedInput.keyDown(.return, in: sheet)
        } check: {
            _ = try settings.screen.textField(showing: name, in: sheet)
        }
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
        settings.app.line.hold(call: "replaceSavePreset")
        for name in ["Car FLAC", "FLAC"] {
            try settings.type(name, into: field, in: sheet)
            try await settings.settled()
            try await pressReturn(sending: name, of: sheet, in: settings)
        }
        return sheet
    }

    /// The editor cancels the older rename as it sends the newer one, which
    /// leaves the newer one alone to hand on.
    private func handOnTheNewerRename(
        of sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        #expect(settings.app.line.handOnHeld(call: "replaceSavePreset"))
        try await settings.settled()
        #expect(!settings.app.line.handOnHeld(call: "replaceSavePreset"))
        settings.app.line.release(call: "replaceSavePreset")
        _ = try settings.screen.textField(showing: "FLAC", in: sheet)
        try settings.expectText("FLAC")
    }

    /// Hands on the two held calls named `name` in the order the app made
    /// them, as core takes them.
    private func handOnInOrder(
        _ name: String,
        in settings: SettingsInteractionWindow
    ) async throws {
        for _ in 1...2 {
            #expect(settings.app.line.handOnHeld(call: name))
            try await settings.settled()
        }
        settings.app.line.release(call: name)
    }
}

/// Core's answer that it stored a rename, with a read that still shows the old
/// name, as after another write put the old name back.
@MainActor
private final class UnstoredRenames {
    private(set) var names: [String] = []

    /// The outputs of `app`'s core, whose renames change nothing.
    func outputs(over app: FakeApp) -> Outputs {
        let core = Outputs(
            handle: app.handle,
            unanswered: app.line.unanswered
        )
        return Outputs(
            subscribeSavePreset: core.subscribeSavePreset,
            replaceSavePreset: { @MainActor preset in
                self.names.append(preset.name)
                return .saved
            }
        )
    }
}
