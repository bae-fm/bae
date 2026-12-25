import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import settings")
struct MacSettingsImportTests {
    @Test(
        "Switching off Identify automatically leaves automatic import available"
    )
    func turningOffIdentificationLeavesImportAvailable() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            config: configWithSavedKey,
            prepare: seedSavedKey
        ) { settings in
            let name = "Identify automatically"
            let toggle = try settings.expectSwitch(name, on: true)
            try await settings.interactHolding(
                .toggleSettingsIdentify,
                call: RecordedCall("setIdentifyAutomatically", "false")
            ) {
                try settings.click(toggle)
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
            .import,
            config: config,
            prepare: seedSavedKey
        ) { settings in
            try await settings.changeSwitch(
                "Import automatically when identified",
                to: true,
                .importSettings(.enableAutomatic),
                calls: [RecordedCall("setImportWhenIdentified", "true")]
            ) {
                try settings.expectSwitch("Identify automatically", on: false)
                let controls = try settings.nodes()
                #expect(
                    !controls.contains {
                        $0.role == kAXPopUpButtonRole
                            && $0.controlName == "Import to"
                    }
                )
            }
        }
    }

    @Test("Turning off MusicBrainz keeps Discogs enabled")
    func disablingMusicBrainzKeepsDiscogsEnabled() async throws {
        try await SettingsInteractionWindow.open(
            .import,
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
                let discogs = try settings.expectSwitch(
                    "Search Discogs",
                    on: true
                )
                #expect(!discogs.enabled)
            }
        }
    }

    @Test("Turning off Discogs with no key keeps MusicBrainz enabled")
    func disablingDiscogsWithoutAKeyKeepsMusicBrainzEnabled() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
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
        try await SettingsInteractionWindow.open(
            .import,
            config: configWithSavedKey,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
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
                            "bae will delete your saved\u{00a0}key.",
                            in: sheet
                        )
                    }
                }
            }
        )
    }

    @Test("Saving a valid Discogs key shows Key saved")
    func savingAValidKeyShowsItWasSaved() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
            try await saveKey(
                "fixture-key",
                .saveSettingsDiscogsKey,
                shows: "Key saved",
                in: settings
            )
        }
    }

    @Test("Choosing This Mac changes the automatic import destination")
    func changingImportDestinationShowsThisMac() async throws {
        var config = configWithSavedKey
        config.importWhenIdentified = true
        try await SettingsInteractionWindow.open(
            .import,
            config: config,
            seed: cloudSeed,
            prepare: seedSavedKey
        ) { settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("Cloud", in: "Import to")
                try await settings.choose(
                    "This Mac",
                    in: "Import to",
                    .importSettings(.changeDestination),
                    calls: [RecordedCall("setImportDestination", "thisDevice")]
                )
            }
        }
    }

    @Test("Turning off automatic import disables the destination pop-up")
    func disablingAutomaticImportDisablesTheDestination() async throws {
        var config = BridgeConfig.fake()
        config.importWhenIdentified = true
        try await SettingsInteractionWindow.open(
            .import,
            config: config,
            seed: cloudSeed
        ) { settings in
            try await settings.changeSwitch(
                "Import automatically when identified",
                to: false,
                .importSettings(.disableAutomatic),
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

extension MacSettingsImportTests {
    @Test(
        "Confirming Turn off clears the saved Discogs key and disables Discogs"
    )
    func confirmingDiscogsOffClearsTheSavedKey() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            config: configWithSavedKey,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.click(
                        settings.control(
                            "Search Discogs",
                            role: kAXCheckBoxRole
                        )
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
            }
        )
    }

    @Test("Check now replaces the unvalidated Discogs warning with Key saved")
    func checkingTheKeyUpdatesItsStatus() async throws {
        var config = configWithSavedKey
        config.discogsTokenStatus = .unvalidated
        try await SettingsInteractionWindow.open(
            .import,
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

    @Test("A key refused after the person leaves the pane shows on an alert")
    func leavingThePaneLeavesTheKeySaving() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            prepare: { app in
                app.handle.fakeSettings.discogsSaveOutcome.change {
                    $0 = .rejected
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    let field = try settings.control(
                        "API key",
                        role: kAXTextFieldRole
                    )
                    try settings.type("refused-key", into: field)
                    try await settings.settled()
                    let save = try settings.control("Save", role: kAXButtonRole)
                    settings.app.line.hold(call: "saveDiscogsToken")
                    try await settings.interact(
                        .leaving(.leaveImportPaneWhileSavingKey),
                        calls: [
                            RecordedCall("saveDiscogsToken", "refused-key")
                        ]
                    ) {
                        try settings.click(save)
                        try await settings.settled("the key to be saved") {
                            !settings.screen.calls("saveDiscogsToken").isEmpty
                        }
                        try settings.click(
                            settings.control("Appearance", role: kAXButtonRole)
                        )
                        try await settings.settled("Appearance to show") {
                            try settings.nodes()
                                .contains { $0.textWords == "Detail" }
                        }
                        #expect(
                            settings.app.line.handOnHeld(
                                call: "saveDiscogsToken"
                            ),
                            "Leaving the pane ended the save"
                        )
                    } check: {
                        let alert = try #require(
                            settings.window.attachedSheet,
                            "The refused key showed no alert"
                        )
                        try settings.expectText(
                            "Could not save the Discogs key: Invalid\u{00a0}key",
                            in: alert
                        )
                    }
                }
            }
        )
    }

    @Test("Saving a refused Discogs key shows Invalid key")
    func savingARefusedKeyShowsInvalidKey() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            prepare: { app in
                app.handle.fakeSettings.discogsSaveOutcome.change {
                    $0 = .rejected
                }
            },
            body: { settings in
                try await saveKey(
                    "refused-key",
                    .rejectSettingsDiscogsKey,
                    shows: "Invalid key",
                    in: settings
                )
            }
        )
    }

    private func saveKey(
        _ key: String,
        _ interaction: Interaction,
        shows status: String,
        in settings: SettingsInteractionWindow
    ) async throws {
        let field = try settings.control("API key", role: kAXTextFieldRole)
        try settings.type(key, into: field)
        try await settings.settled()
        let save = try settings.control("Save", role: kAXButtonRole)
        try await settings.interactHolding(
            interaction,
            call: RecordedCall("saveDiscogsToken", key)
        ) {
            try settings.click(save)
        } whileHeld: { () throws in
            try settings.expectText("Checking the key with Discogs…")
            #expect(try !settings.control("Save", role: kAXButtonRole).enabled)
        } check: {
            try settings.expectText(status)
        }
    }

    private var configWithSavedKey: BridgeConfig {
        var config = BridgeConfig.fake()
        config.discogsTokenStatus = .valid
        config.discogsUsable = true
        config.lookupCatalogs = [BridgeLookupCatalog.musicBrainz, .discogs]
            .map {
                BridgeLookupCatalogSetting(
                    catalog: $0,
                    availability: .on,
                    canChange: true
                )
            }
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
