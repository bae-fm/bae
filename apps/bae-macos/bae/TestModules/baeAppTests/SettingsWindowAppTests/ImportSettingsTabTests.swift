import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import settings")
struct ImportSettingsTabTests {
    @Test(
        "Switching off Identify automatically leaves automatic import available"
    )
    func turningOffIdentificationLeavesImportAvailable() async throws {
        try await SettingsInteractionWindow.open(
            .importing,
            config: configWithSavedKey,
            prepare: seedSavedKey
        ) { settings in
            let name = "Identify automatically"
            try settings.expectSwitch(name, on: true)
            let toggle = try settings.control(name, role: kAXCheckBoxRole)
            let line = settings.app.line
            let method = "setIdentifyAutomatically"
            let call = RecordedCall(method, "false")
            line.hold(call: method)
            defer { line.handOnHeld(call: method) }
            try await settings.interact(.toggleSettingsIdentify, calls: [call])
            {
                try settings.click(toggle)
                try await Wait.untilSettled(
                    "the identification preference write",
                    window: settings.window,
                    fake: line
                ) {
                    line.calls.all.contains(call)
                }
                try #require(line.handOnHeld(call: method))
            } check: {
                try settings.expectSwitch(name, on: false)
                let automatic = try settings.control(
                    "Import automatically when identified",
                    role: kAXCheckBoxRole
                )
                #expect(automatic.enabled)
            }
        }
    }

    @Test("Automatic import can turn on while automatic identification is off")
    func enablingAutomaticImportDoesNotEnableIdentification() async throws {
        var config = configWithSavedKey
        config.identifyAutomatically = false
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            prepare: seedSavedKey
        ) { settings in
            try await settings.changeSwitch(
                "Import automatically when identified",
                to: true,
                .toggleSettingsAutoImport,
                calls: [RecordedCall("setImportWhenIdentified", "true")]
            ) {
                try settings.expectSwitch("Identify automatically", on: false)
            }
        }
    }

    @Test("Turning off MusicBrainz keeps Discogs enabled")
    func disablingMusicBrainzKeepsDiscogsEnabled() async throws {
        try await SettingsInteractionWindow.open(
            .importing,
            config: configWithSavedKey,
            prepare: seedSavedKey
        ) { settings in
            try await settings.changeSwitch(
                "Search MusicBrainz",
                to: false,
                .toggleSettingsMusicBrainz,
                calls: [
                    RecordedCall(
                        "setMetadataSourceEnabled",
                        "musicBrainz, false"
                    )
                ]
            ) {
                try settings.expectSwitch("Search Discogs", on: true)
            }
        }
    }

    @Test("Turning off Discogs with no key keeps MusicBrainz enabled")
    func disablingDiscogsWithoutAKeyKeepsMusicBrainzEnabled() async throws {
        try await SettingsInteractionWindow.open(.importing) { settings in
            try await settings.changeSwitch(
                "Search Discogs",
                to: false,
                .toggleSettingsDiscogs,
                calls: [
                    RecordedCall("setMetadataSourceEnabled", "discogs, false")
                ]
            ) {
                try settings.expectSwitch("Search MusicBrainz", on: true)
                #expect(settings.window.attachedSheet == nil)
            }
        }
    }

    @Test("Turning off Discogs with a saved key asks before deleting it")
    func disablingDiscogsWithAKeyAsksFirst() async throws {
        var config = BridgeConfig.fake()
        config.discogsTokenStatus = .valid
        config.discogsUsable = true
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                let toggle = try settings.control(
                    "Search Discogs",
                    role: kAXCheckBoxRole
                )
                try await settings.interact(.askToDisableSettingsDiscogs) {
                    try settings.click(toggle)
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText("Turn off Discogs?", in: sheet)
                    try settings.expectText(
                        "bae will delete your saved key.",
                        in: sheet
                    )
                }
            }
        )
    }

    @Test("Saving a valid Discogs key shows Key saved")
    func savingAValidKeyShowsItWasSaved() async throws {
        try await SettingsInteractionWindow.open(.importing) { settings in
            let field = try settings.control("API key", role: kAXTextFieldRole)
            try settings.type("fixture-key", into: field)
            try await settings.settled()
            let save = try settings.control("Save", role: kAXButtonRole)
            try await settings.interact(
                .saveSettingsDiscogsKey,
                calls: [RecordedCall("saveDiscogsToken", "fixture-key")]
            ) {
                try settings.click(save)
            } check: {
                try settings.expectText("Key saved")
            }
        }
    }

    @Test("Choosing This Mac changes the automatic import destination")
    func changingImportDestinationShowsThisMac() async throws {
        var config = configWithSavedKey
        config.importWhenIdentified = true
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            seed: cloudSeed,
            prepare: seedSavedKey
        ) { settings in
            try settings.expectChoice("Cloud", in: "Import to")
            try await settings.choose(
                "This Mac",
                in: "Import to",
                .changeSettingsImportDestination,
                calls: [RecordedCall("setImportDestination", "thisDevice")]
            )
        }
    }

    @Test("Turning off automatic import disables the destination pop-up")
    func disablingAutomaticImportDisablesTheDestination() async throws {
        var config = BridgeConfig.fake()
        config.importWhenIdentified = true
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            seed: cloudSeed
        ) { settings in
            try await settings.changeSwitch(
                "Import automatically when identified",
                to: false,
                .disableSettingsAutoImport,
                calls: [RecordedCall("setImportWhenIdentified", "false")]
            ) { () throws in
                #expect(
                    try !settings.control("Import to", role: kAXPopUpButtonRole)
                        .enabled
                )
            }
        }
    }
}

extension ImportSettingsTabTests {
    @Test(
        "Confirming Turn off clears the saved Discogs key and disables Discogs"
    )
    func confirmingDiscogsOffClearsTheSavedKey() async throws {
        var config = BridgeConfig.fake()
        config.discogsTokenStatus = .valid
        config.discogsUsable = true
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try settings.click(
                    settings.control("Search Discogs", role: kAXCheckBoxRole)
                )
                try await settings.settled()
                let sheet = try #require(settings.window.attachedSheet)
                let turnOff = try settings.control(
                    "Turn off",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .confirmDisableSettingsDiscogs,
                    calls: [
                        RecordedCall(
                            "setMetadataSourceEnabled",
                            "discogs, false"
                        ),
                        RecordedCall("revalidateDiscogsToken"),
                    ]
                ) {
                    try settings.click(turnOff, in: sheet)
                } check: {
                    try settings.expectSwitch("Search Discogs", on: false)
                    let words = try settings.nodes().compactMap(\.textWords)
                    #expect(!words.contains("Key saved"))
                }
            }
        )
    }

    @Test("Check now replaces the unvalidated Discogs warning with Key saved")
    func checkingTheKeyUpdatesItsStatus() async throws {
        var config = BridgeConfig.fake()
        config.discogsTokenStatus = .unvalidated
        try await SettingsInteractionWindow.open(
            .importing,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try settings.expectText("Key not checked")
                settings.app.handle.fakeSettings.discogsRecheckStatus.change {
                    $0 = .valid
                }
                let check = try settings.control(
                    "Check now",
                    role: kAXButtonRole
                )
                try await settings.interact(
                    .checkSettingsDiscogsKey,
                    calls: [RecordedCall("revalidateDiscogsToken")]
                ) {
                    try settings.click(check)
                } check: {
                    try settings.expectText("Key saved")
                }
            }
        )
    }

    @Test("Saving a refused Discogs key shows Invalid key")
    func savingARefusedKeyShowsInvalidKey() async throws {
        try await SettingsInteractionWindow.open(
            .importing,
            prepare: { app in
                app.handle.fakeSettings.discogsSaveOutcome.change {
                    $0 = .rejected
                }
            },
            body: { settings in
                let field = try settings.control(
                    "API key",
                    role: kAXTextFieldRole
                )
                try settings.type("refused-key", into: field)
                try await settings.settled()
                let save = try settings.control("Save", role: kAXButtonRole)
                try await settings.interact(
                    .rejectSettingsDiscogsKey,
                    calls: [RecordedCall("saveDiscogsToken", "refused-key")]
                ) {
                    try settings.click(save)
                } check: {
                    try settings.expectText("Invalid key")
                }
            }
        )
    }

    private var configWithSavedKey: BridgeConfig {
        var config = BridgeConfig.fake()
        config.discogsTokenStatus = .valid
        config.discogsUsable = true
        return config
    }

    private func seedSavedKey(_ app: FakeApp) {
        app.handle.fakeSettings.discogsToken.change { $0 = "fixture-key" }
    }

    private var cloudSeed: LibrarySessionSeed {
        LibrarySessionSeed(
            uploadsPaused: false,
            saving: LibrarySessionSeed.fake.saving,
            recordedStorage: BridgeRecordedStorage(
                location: .s3(
                    bucket: "fixture-bucket",
                    region: "us-east-1",
                    endpoint: nil,
                    profile: nil
                ),
                access: nil
            )
        )
    }
}
