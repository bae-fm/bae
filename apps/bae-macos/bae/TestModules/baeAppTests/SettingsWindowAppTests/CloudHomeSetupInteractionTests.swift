import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.2 *Choosing where, on macOS*: the cloud home setup sheet that
/// *Set up a cloud home…* opens, its list of providers, the S3 form and the
/// restore code setup ends on.
@MainActor
@Suite("Cloud home setup interactions", .serialized)
struct CloudHomeSetupInteractionTests {
    private static let s3Summary = "S3 storage you manage."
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
                    "Set up a cloud home…",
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
        try settings.nodes(in: sheet)
            .filter { node in
                guard node.role == kAXRadioButtonRole,
                    case .number(let value) = node.value
                else { return false }
                return value == 1
            }
            .compactMap(\.controlName)
    }

    private static func isSelected(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> Bool {
        let names = try selected(settings, sheet)
        return names.count == 1 && names[0].hasSuffix(summary)
    }

    private static func expectSelected(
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
    private static func find(
        _ name: String,
        _ role: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> AccessibilityTree.Node? {
        try settings.nodes(in: sheet)
            .first { $0.role == role && $0.controlName == name }
    }

    private static func field(
        _ name: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> AccessibilityTree.Node {
        try settings.control(name, role: kAXTextFieldRole, in: sheet)
    }

    private static func choose(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try settings.click(provider(summary, settings, sheet), in: sheet)
        try await settings.settled("the provider to be chosen") {
            try isSelected(summary, settings, sheet)
        }
    }

    private static func continueToS3(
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

    /// Continues to the S3 form and fills it in, which turns Set up on.
    private static func fillS3(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await continueToS3(settings, sheet)
        for (name, text) in [
            ("Region", "eu-west-1"),
            ("Bucket", "household-music"),
            ("Access key ID", "AKIAEXAMPLE"),
            ("Secret access key", "secret"),
        ] {
            try settings.type(
                text,
                into: field(name, settings, sheet),
                in: sheet
            )
            try await settings.settled()
        }
        try await settings.settled("Set up to turn on") {
            try find("Set up", kAXButtonRole, settings, sheet)?.enabled == true
        }
    }

    /// The Library pane with its setup sheet open on the list of providers,
    /// over a core whose library has no cloud home.
    private static func open(
        _ body: (SettingsInteractionWindow, NSWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            restoreCode: BridgeRestoreCodeShare(
                code: "SETUPCODE0001",
                maskedGroups: ["SETU", "••••", "•••1"],
                qrText: "SETUPCODE0001"
            )
        ) { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control(
                        "Set up a cloud home…",
                        role: kAXButtonRole
                    )
                )
                try await settings.settled("the setup sheet to open") {
                    settings.window.attachedSheet != nil
                }
                let sheet = try #require(settings.window.attachedSheet)
                try await body(settings, sheet)
            }
        }
    }
}
