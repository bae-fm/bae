import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import BaeKitStore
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

/// The format editor closed while a write of the person's runs, and opened
/// again before it returns.
extension SaveAsSettingsInteractionTests {
    @Test("A sheet opened again shows the format still being written")
    func aSheetOpenedAgainShowsTheFormatStillBeingWritten() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                answerOpus(in: settings)
                settings.app.line.hold(call: "changeSavePresetFormat")
                let again = try await openAgain("MP3", in: settings) { sheet in
                    try await settings.choose(
                        "Opus",
                        in: "Format",
                        .saveFormat(.changeCodec),
                        calls: [opusCall],
                        window: sheet
                    )
                }
                try settings.expectChoice("Opus", in: "Format", of: again)

                try await handOnInOrder(
                    ["changeSavePresetFormat"],
                    in: settings
                )
                try settings.expectChoice(
                    "192 kbps",
                    in: "Bitrate",
                    of: again
                )
                try await settings.choose(
                    "160 kbps",
                    in: "Bitrate",
                    .saveFormat(.changeBitrate),
                    calls: [bitrateCall("mp3", 160)],
                    window: again
                )
            }
        }
    }

    @Test("A rate chosen in a sheet opened again waits for the one before")
    func aRateChosenInASheetOpenedAgainWaitsForTheOneBefore() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "changeSavePresetQuality")
                let again = try await openAgain("MP3", in: settings) { sheet in
                    try await settings.choose(
                        "192 kbps",
                        in: "Bitrate",
                        .saveFormat(.changeBitrate),
                        calls: [bitrateCall("mp3", 192)],
                        window: sheet
                    )
                }
                try settings.expectChoice(
                    "192 kbps",
                    in: "Bitrate",
                    of: again
                )
                // The second change waits for the closed sheet's.
                try await settings.choose(
                    "224 kbps",
                    in: "Bitrate",
                    .saveFormat(.changeBitrate),
                    calls: [],
                    window: again
                )

                try await handOnInOrder(
                    ["changeSavePresetQuality", "changeSavePresetQuality"],
                    in: settings
                )
                #expect(
                    settings.app.handle.fakeSettings.storedPreset("mp3")?.codec
                        == .mp3(bitrateKbps: 224)
                )
                try settings.expectChoice(
                    "224 kbps",
                    in: "Bitrate",
                    of: again
                )
            }
        }
    }

    @Test("A sheet opened again shows the name still being written")
    func aSheetOpenedAgainShowsTheNameStillBeingWritten() async throws {
        try await SettingsInteractionWindow.open(.saveAs) { settings in
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "renameSavePreset")
                let again = try await openAgain("FLAC", in: settings) { sheet in
                    try await type("Car FLAC", into: sheet, in: settings)
                    try await pressReturn(
                        on: "Car FLAC",
                        calls: [renameCall("Car FLAC")],
                        of: sheet,
                        in: settings
                    )
                }
                _ = try settings.screen.textField(
                    showing: "Car FLAC",
                    in: again
                )

                try await handOnInOrder(["renameSavePreset"], in: settings)
                #expect(
                    settings.screen.calls("renameSavePreset").count == 1
                )
                _ = try settings.screen.textField(
                    showing: "Car FLAC",
                    in: again
                )
                try settings.expectText("Car FLAC")
            }
        }
    }

    @Test("A sheet opened again marks the name it shows once core refuses it")
    func aSheetOpenedAgainMarksTheNameItShowsOnceRefused() async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "renameSavePreset")
                let again = try await openAgain("FLAC", in: settings) { sheet in
                    try await type("MP3", into: sheet, in: settings)
                    try await pressReturn(
                        on: "MP3",
                        calls: [renameCall("MP3")],
                        of: sheet,
                        in: settings
                    )
                }

                try await handOnInOrder(["renameSavePreset"], in: settings)
                #expect(again.attachedSheet == nil)
                _ = try settings.screen.textField(showing: "MP3", in: again)
                try settings.expectText(
                    "Another format has this name.",
                    in: again
                )
            }
        }
    }

    @Test(
        "A sheet opened again after a name is refused shows the stored name"
    )
    func aSheetOpenedAgainAfterANameIsRefusedShowsTheStoredName()
        async throws
    {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let sheet = try await openFormat("FLAC", in: settings)
                answerPreview(of: .flac(bitDepth: .bits16), in: settings)
                settings.app.line.hold(call: "renameSavePreset")
                settings.app.line.hold(call: "changeSavePresetQuality")
                try await type("MP3", into: sheet, in: settings)
                try await pressReturn(
                    on: "MP3",
                    calls: [renameCall("MP3")],
                    of: sheet,
                    in: settings
                )
                // The bit depth waits for the name, so the format still has
                // an unanswered write once core refuses the name.
                try await settings.choose(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    .saveFormat(.changeBitDepth),
                    window: sheet
                )
                try await close(sheet, in: settings)
                #expect(
                    settings.app.line.handOnHeld(call: "renameSavePreset")
                )
                try await settings.settled("the refusal's alert") {
                    settings.window.attachedSheet != nil
                }
                try await settings.screen.closeAlert(
                    saying: "Another format has this name."
                )

                let again = try await openFormat("FLAC", in: settings)
                _ = try settings.screen.textField(showing: "FLAC", in: again)
                try settings.expectChoice(
                    BridgeSaveBitDepth.bits16.label,
                    in: "Bit depth",
                    of: again
                )
                try await handOnInOrder(
                    ["changeSavePresetQuality"],
                    in: settings
                )
                settings.app.line.release(call: "renameSavePreset")
            }
        }
    }

    @Test("A lossy codec read during a rate's write shows its own rate")
    func aLossyCodecReadDuringARatesWriteShowsItsOwnRate() async throws {
        try await readACodecDuringARatesWrite(
            BridgeSavePreset(
                id: "mp3",
                name: "Opus",
                codec: .opusOgg(bitrateKbps: 192)
            ),
            picking: "Opus",
            shows: "192 kbps",
            in: "Bitrate"
        )
    }

    @Test("A lossless codec read during a rate's write shows its bit depth")
    func aLosslessCodecReadDuringARatesWriteShowsItsBitDepth() async throws {
        try await readACodecDuringARatesWrite(
            BridgeSavePreset(
                id: "mp3",
                name: "FLAC (2)",
                codec: .flac(bitDepth: .sameAsSource)
            ),
            picking: "FLAC",
            shows: BridgeSaveBitDepth.sameAsSource.label,
            in: "Bit depth"
        )
    }

    /// Changes the MP3 format to `changed`, the line `line` of the Format
    /// menu, with the read of the change failing, so the sheet still lists
    /// MP3's rates. Picks 224 kbps there, which `changed` does not take, and
    /// opens the editor again while that write runs, which reads the new
    /// codec: its `row` then shows `value`.
    private func readACodecDuringARatesWrite(
        _ changed: BridgeSavePreset,
        picking line: String,
        shows value: String,
        in row: String
    ) async throws {
        try await SettingsInteractionWindow.open(.saveAs, seed: twoFormats) {
            settings in
            try await settings.withKeyFocus {
                let fake = settings.app.handle.fakeSettings
                fake.answerFormatChange(
                    of: "mp3",
                    to: changed.codec.format,
                    with: changed
                )
                fake.presetReadError.change { $0 = Self.diskFull }
                let again = try await openAgain(
                    "MP3",
                    then: changed.name,
                    in: settings
                ) { sheet in
                    let format = try settings.control(
                        "Format",
                        role: kAXPopUpButtonRole,
                        in: sheet
                    )
                    try settings.click(format, in: sheet)
                    try await settings.settled("the Format menu") {
                        OpenMenu.line(line) != nil
                    }
                    try OpenMenu.press(line)
                    try await settings.settled("the format's read to fail") {
                        sheet.attachedSheet != nil
                    }
                    try await settings.screen.closeAlert(
                        saying: "The disk is full"
                    )
                    fake.presetReadError.change { $0 = nil }
                    settings.app.line.hold(call: "changeSavePresetQuality")
                    try await settings.choose(
                        "224 kbps",
                        in: "Bitrate",
                        .saveFormat(.changeBitrate),
                        calls: [bitrateCall("mp3", 224)],
                        window: sheet
                    )
                }
                try settings.expectChoice(
                    changed.codec.format.label,
                    in: "Format",
                    of: again
                )
                try settings.expectChoice(value, in: row, of: again)

                // Core refuses the bitrate.
                fake.presetWriteError.change { $0 = Self.diskFull }
                #expect(
                    settings.app.line.handOnHeld(
                        call: "changeSavePresetQuality"
                    )
                )
                try await settings.settled("the bitrate's alert") {
                    again.attachedSheet != nil
                }
                try await settings.screen.closeAlert(saying: "The disk is full")
                settings.app.line.release(call: "changeSavePresetQuality")
            }
        }
    }

    @Test("A format editor that closed lets its writes go")
    func aClosedFormatEditorLetsItsWritesGo() async throws {
        // What SwiftUI lets go once the window has closed goes only while this
        // loop runs.
        await PooledRunLoop.begin()
        defer { PooledRunLoop.end() }
        weak var kept: SavePresetWrites?
        do {
            let writes = SavePresetWrites()
            kept = writes
            try await AppHostedWindow.with(
                SavePresetEditor(
                    preset: BridgeSavePreset(
                        id: "flac",
                        name: "FLAC",
                        codec: .flac(bitDepth: .sameAsSource)
                    ),
                    writes: writes,
                    isPresented: { true },
                    changeFormat: { _ in },
                    changeQuality: { _ in },
                    rename: { _ in .saved }
                ),
                in: .stores,
                size: NSSize(width: 480, height: 300)
            ) { _, host in
                try await SnapshotTestSupport.settle(host)
            }
        }
        try await SnapshotTestSupport.untilReleased(
            "the format editor's SavePresetWrites"
        ) {
            kept
        }
    }

    @Test(
        "A new format opened from its row before the add returns has one sheet"
    )
    func aNewFormatOpenedFromItsRowBeforeTheAddReturnsHasOneSheet()
        async throws
    {
        let preset = BridgeSavePreset(
            id: "flac-2",
            name: "FLAC (2)",
            codec: .flac(bitDepth: .sameAsSource)
        )
        try await SettingsInteractionWindow.open(
            .saveAs,
            outputs: Self.outputsReturningAnAddLater(over:),
            prepare: { app in
                app.handle.fakeSettings.newFormat.change { $0 = preset }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    settings.app.line.hold(call: Self.addReturns)
                    let add = try settings.control(
                        "Add format…",
                        role: kAXButtonRole
                    )
                    try settings.click(add)
                    try await settings.settled()
                    let sheet = try await openFormat(preset.name, in: settings)

                    #expect(
                        settings.app.line.handOnHeld(call: Self.addReturns)
                    )
                    try await settings.settled()
                    #expect(settings.window.attachedSheet === sheet)
                    try await close(sheet, in: settings)
                    settings.app.line.release(call: Self.addReturns)
                }
            }
        )
    }

    private static let addReturns = "addNewSavePreset returns"

    private static let diskFull = BridgeError.Diagnostic(
        category: .config,
        detail: "The disk is full"
    )

    /// The outputs of `app`'s core, whose add returns in a turn of its own
    /// once the format is stored and the pane lists it.
    private static func outputsReturningAnAddLater(over app: FakeApp)
        -> Outputs
    {
        let line = app.line
        let core = Outputs(
            handle: app.handle,
            unanswered: line.unanswered,
            bugReporter: BugReports(RecordingBugReporter())
        )
        return Outputs(
            subscribeSavePreset: core.subscribeSavePreset,
            addNewSavePreset: { @MainActor in
                let id = try await core.addNewSavePreset()
                try await line.waitToSend(addReturns, "")
                return id
            }
        )
    }

    /// Answers a change of the MP3 format to Opus, after which core names it
    /// for that.
    private func answerOpus(in settings: SettingsInteractionWindow) {
        settings.app.handle.fakeSettings.answerFormatChange(
            of: "mp3",
            to: .opusOgg,
            with: BridgeSavePreset(
                id: "mp3",
                name: "Opus",
                codec: .opusOgg(bitrateKbps: 192)
            )
        )
    }

    /// The call that switches the MP3 format to Opus.
    private var opusCall: RecordedCall {
        RecordedCall(
            "changeSavePresetFormat",
            "mp3, \(BridgeSaveFormat.opusOgg), \(Outputs.zeroDigit)"
        )
    }

    /// Clicks Done in the format editor `sheet`.
    private func close(
        _ sheet: NSWindow,
        in settings: SettingsInteractionWindow
    ) async throws {
        let done = try settings.control(
            "Done",
            role: kAXButtonRole,
            in: sheet
        )
        try settings.click(done, in: sheet)
        try await settings.settled("the editor to close") {
            settings.window.attachedSheet == nil
        }
    }

    /// Opens the editor of the format whose row says `name`, runs `body` on
    /// it and closes it, shows another page and then Save as again, which
    /// makes the pane anew, and opens the editor of the format whose row says
    /// `newName`, or else `name`. The first editor's window goes first, so that
    /// its views no longer run.
    private func openAgain(
        _ name: String,
        then newName: String? = nil,
        in settings: SettingsInteractionWindow,
        _ body: (NSWindow) async throws -> Void
    ) async throws -> NSWindow {
        weak var closed: NSWindow?
        do {
            let sheet = try await openFormat(name, in: settings)
            closed = sheet
            try await body(sheet)
            try await close(sheet, in: settings)
        }
        try await SnapshotTestSupport.untilReleased(
            "the closed format editor's window",
            within: .seconds(5)
        ) {
            closed
        }
        for page in [SettingsPage.library, .saveAs] {
            settings.navigation.open(page) {}
            try await settings.settled()
        }
        return try await openFormat(newName ?? name, in: settings)
    }
}
