import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.2 *Choosing where, on macOS*: the cloud home setup sheet that
/// *Set up sync…* opens, its list of providers, the S3 form and the
/// restore code setup ends on.
@MainActor
@Suite("Cloud home setup interactions", .serialized)
struct CloudHomeSetupInteractionTests {
    static let s3Summary = "S3 storage you manage."
    static let dropboxSummary = "A shared folder in your Dropbox."
    private static let thisMacSummary =
        "Your devices connect to this Mac, with no cloud account."
    private static let iCloudSummary =
        "Uses the Apple Account this Mac is signed in to."

    @Test("Clicking a provider's row selects it")
    func clickingAProviderSelectsIt() async throws {
        try await Self.open { settings, sheet in
            try Self.expectSelected(Self.iCloudSummary, settings, sheet)
            let s3 = try Self.provider(Self.s3Summary, settings, sheet)
            try await settings.interact(.cloudHomeSetup(.chooseProvider)) {
                try settings.click(s3, in: sheet)
            } check: {
                try Self.expectSelected(Self.s3Summary, settings, sheet)
                #expect(settings.window.attachedSheet === sheet)
            }
        }
    }

    @Test("Continue opens the chosen provider's screen")
    func continueOpensTheProvidersScreen() async throws {
        try await Self.open { settings, sheet in
            try await Self.choose(Self.s3Summary, settings, sheet)
            let next = try settings.control(
                "Continue",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(.cloudHomeSetup(.continueToProvider)) {
                try settings.click(next, in: sheet)
            } check: {
                _ = try Self.field("Bucket", settings, sheet)
                _ = try settings.control(
                    "Set up",
                    role: kAXButtonRole,
                    in: sheet
                )
            }
        }
    }

    @Test("Cancel on a provider's screen goes back to the list")
    func cancelOnAProvidersScreenGoesBack() async throws {
        try await Self.open { settings, sheet in
            try await Self.continueToS3(settings, sheet)
            let cancel = try settings.control(
                "Cancel",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(.cloudHomeSetup(.leaveProviderScreen)) {
                try settings.click(cancel, in: sheet)
            } check: {
                try Self.expectSelected(Self.s3Summary, settings, sheet)
                #expect(settings.window.attachedSheet === sheet)
            }
        }
    }

    @Test("Cancel on the list closes the sheet")
    func cancelOnTheListClosesTheSheet() async throws {
        try await Self.open { settings, sheet in
            let cancel = try settings.control(
                "Cancel",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(.cloudHomeSetup(.closeProviderList)) {
                try settings.click(cancel, in: sheet)
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
            } check: {
                _ = try settings.control(
                    "Set up sync…",
                    role: kAXButtonRole
                )
            }
        }
    }

    @Test(
        "Set up on the S3 form connects the bucket and shows the restore code"
    )
    func setUpOnS3ShowsTheRestoreCode() async throws {
        try await Self.open { settings, sheet in
            try await Self.fillS3(settings, sheet)
            let setUp = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.setUpS3),
                calls: [
                    RecordedCall(
                        "saveSyncConfig",
                        "household-music, eu-west-1, AKIAEXAMPLE"
                    ),
                    RecordedCall("generateRestoreCode"),
                ]
            ) {
                try settings.click(setUp, in: sheet)
            } check: {
                try settings.expectText("Restore code", in: sheet)
                _ = try settings.control("Done", role: kAXButtonRole, in: sheet)
            }
        }
    }

    @Test("Done on the restore code closes the sheet on the Sync page")
    func doneClosesTheSheet() async throws {
        try await Self.open { settings, sheet in
            try await Self.fillS3(settings, sheet)
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the restore code to show") {
                try Self.find("Done", kAXButtonRole, settings, sheet) != nil
            }
            let done = try settings.control(
                "Done",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(.cloudHomeSetup(.finishSetup)) {
                try settings.click(done, in: sheet)
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
            } check: {
                #expect(settings.window.attachedSheet == nil)
                _ = try settings.control("Back to Library", role: kAXButtonRole)
            }
        }
    }

    @Test("Escape on the restore code leaves it on screen until Done")
    func escapeOnTheRestoreCodeDoesNothing() async throws {
        try await Self.open { settings, sheet in
            try await Self.fillS3(settings, sheet)
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the restore code to show") {
                try Self.find("Done", kAXButtonRole, settings, sheet) != nil
            }
            try await settings.interact(
                .cloudHomeSetup(.escapeRestoreCode)
            ) {
                try HostedInput.dispatch(.escape, in: sheet)
            } check: {
                #expect(settings.window.attachedSheet === sheet)
                try settings.expectText("Restore code", in: sheet)
            }
            let done = try settings.control(
                "Done",
                role: kAXButtonRole,
                in: sheet
            )
            try settings.click(done, in: sheet)
            try await settings.settled("the sheet to close") {
                settings.window.attachedSheet == nil
            }
        }
    }
    @Test("A restore code that answers after Done shows on the Sync page")
    func aRestoreCodeThatAnswersAfterDoneShowsOnTheSyncPage() async throws {
        try await Self.open { settings, sheet in
            let line = settings.app.line
            try await Self.fillS3(settings, sheet)
            line.hold(call: "generateRestoreCode")
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the restore code's screen to show") {
                try Self.find("Done", kAXButtonRole, settings, sheet) != nil
            }
            // Core records the storage as the setup ends, and the Library
            // pane then makes its own restore code.
            settings.app.handle.fakeSettings.deliverRecordedStorage(.fakeS3())
            try await settings.settled("the pane to ask for its code") {
                line.waitingCalls.filter { $0.name == "generateRestoreCode" }
                    .count == 2
            }
            let done = try settings.control(
                "Done",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.finishSetupBeforeTheCode)
            ) {
                try settings.click(done, in: sheet)
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
            } check: {
                _ = try settings.control("Back to Library", role: kAXButtonRole)
                let shown = try settings.nodes().map(\.controlName)
                #expect(!shown.contains("Show"))
            }
            line.release(call: "generateRestoreCode")
            try await settings.settled("the code to show") {
                try settings.nodes().contains { $0.controlName == "Show" }
            }
        }
    }

    @Test("Set up on This Mac makes the shared copy and shows the restore code")
    func setUpOnThisMacShowsTheRestoreCode() async throws {
        try await Self.open { settings, sheet in
            try await Self.continueToThisMac(settings, sheet)
            try settings.expectText(
                "Your other devices can connect while this library is open in bae and this Mac is awake. The library’s shared copy will be on this Mac alone. If you lose this Mac, your other devices keep only what they already have.",
                in: sheet
            )
            let setUp = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.setUpThisMac),
                calls: [
                    RecordedCall("keepLibraryHere"),
                    RecordedCall("generateRestoreCode"),
                ]
            ) {
                try settings.click(setUp, in: sheet)
            } check: {
                try settings.expectText(
                    "Print this code or save it in a password manager. It adds a new device while this Mac keeps this library. It cannot bring the library back if you lose this Mac.",
                    in: sheet
                )
                _ = try settings.control("Done", role: kAXButtonRole, in: sheet)
            }
        }
    }

    @Test("A full disk stops the setup on This Mac, and Set up tries again")
    func aFullDiskStopsTheSetupOnThisMac() async throws {
        try await Self.open(
            prepare: {
                $0.handle.fakeSync.setupError.change {
                    $0 = .Diagnostic(category: .diskFull, detail: "ENOSPC")
                }
            },
            { settings, sheet in
                try await Self.continueToThisMac(settings, sheet)
                let setUp = try settings.control(
                    "Set up",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .cloudHomeSetup(.setUpThisMacThatFails),
                    calls: [RecordedCall("keepLibraryHere")]
                ) {
                    try settings.click(setUp, in: sheet)
                } check: {
                    try settings.expectText(
                        "Could not create the shared copy",
                        in: sheet
                    )
                    try settings.expectText(
                        "There is no space left on this Mac.",
                        in: sheet
                    )
                    _ = try settings.control(
                        "Set up",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        )
    }
}

extension CloudHomeSetupInteractionTests {
    /// The radio of the provider whose line is `summary`.
    private static func provider(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> AccessibilityTree.Node {
        let nodes = try settings.nodes(in: sheet)
        return try #require(
            nodes.first {
                $0.role == kAXRadioButtonRole
                    && ($0.controlName?.hasSuffix(summary) ?? false)
            },
            "the sheet has no provider \(summary): \(nodes.map(\.controlName))"
        )
    }

    /// The names of the providers whose radio is on.
    private static func selected(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> [String] {
        AccessibilityTree.selectedRadioNames(
            in: try settings.nodes(in: sheet)
        )
    }

    private static func isSelected(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> Bool {
        let names = try selected(settings, sheet)
        return names.count == 1 && names[0].hasSuffix(summary)
    }

    static func expectSelected(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws {
        let names = try selected(settings, sheet)
        #expect(
            names.count == 1 && names[0].hasSuffix(summary),
            "\(names)"
        )
    }

    /// The control named `name` in the sheet, if it shows one yet.
    static func find(
        _ name: String,
        _ role: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> AccessibilityTree.Node? {
        try settings.nodes(in: sheet)
            .first { $0.role == role && $0.controlName == name }
    }

    static func field(
        _ name: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> AccessibilityTree.Node {
        try settings.control(name, role: kAXTextFieldRole, in: sheet)
    }

    static func choose(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try settings.click(provider(summary, settings, sheet), in: sheet)
        try await settings.settled("the provider to be chosen") {
            try isSelected(summary, settings, sheet)
        }
    }

    static func continueToS3(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await choose(s3Summary, settings, sheet)
        try settings.click(
            settings.control("Continue", role: kAXButtonRole, in: sheet),
            in: sheet
        )
        try await settings.settled("the S3 form to show") {
            try find("Bucket", kAXTextFieldRole, settings, sheet) != nil
        }
    }

    /// Continues to the step that makes this Mac keep the library.
    private static func continueToThisMac(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await choose(thisMacSummary, settings, sheet)
        try settings.click(
            settings.control("Continue", role: kAXButtonRole, in: sheet),
            in: sheet
        )
        try await settings.settled("the step of This Mac to show") {
            try find("Set up", kAXButtonRole, settings, sheet) != nil
        }
    }

    /// Continues to the S3 form and fills it in, which turns Set up on.
    static func fillS3(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await continueToS3(settings, sheet)
        try await typeS3(
            [
                ("Region", "eu-west-1"),
                ("Bucket", "household-music"),
                ("Access key ID", "AKIAEXAMPLE"),
                ("Secret access key", "secret"),
            ],
            settings,
            sheet
        )
        try await settings.settled("Set up to turn on") {
            try find("Set up", kAXButtonRole, settings, sheet)?.enabled == true
        }
    }

    /// Types each text into the S3 form's field of its name.
    static func typeS3(
        _ values: [(String, String)],
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        for (name, text) in values {
            try settings.type(
                text,
                into: field(name, settings, sheet),
                in: sheet
            )
            try await settings.settled()
        }
    }

    /// The Library pane with its setup sheet open on the list of providers,
    /// over a core whose library has no cloud home.
    static func open(
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (SettingsInteractionWindow, NSWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            restoreCode: BridgeRestoreCodeShare(
                code: "SETUPCODE0001",
                maskedGroups: ["SETU", "••••", "•••1"],
                qrText: "SETUPCODE0001"
            ),
            prepare: prepare
        ) { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control(
                        "Set up sync…",
                        role: kAXButtonRole
                    )
                )
                let sheet = try await settings.screen.openSheet()
                try await body(settings, sheet)
            }
        }
    }
}
