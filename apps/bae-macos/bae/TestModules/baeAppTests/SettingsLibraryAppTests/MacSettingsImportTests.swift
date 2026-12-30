import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import SettingsWindow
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
                .settings(.toggleSettingsIdentify),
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
                .settings(.toggleSettingsMusicBrainz),
                calls: [
                    RecordedCall(
                        "setMetadataSourceEnabled",
                        "musicBrainz, official, false"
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
                .settings(.toggleSettingsDiscogs),
                calls: [
                    RecordedCall(
                        "setMetadataSourceEnabled",
                        "discogs, official, false"
                    )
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
                    try await settings.interact(
                        .settings(.askToDisableSettingsDiscogs)
                    ) {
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
                .settings(.saveSettingsDiscogsKey),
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
                        .settings(.confirmDisableSettingsDiscogs),
                        calls: [
                            RecordedCall(
                                "setMetadataSourceEnabled",
                                "discogs, official, false"
                            )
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
                    .settings(.checkSettingsDiscogsKey),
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

    @Test("A key refused after Discogs goes off opens the alert")
    func aKeyRefusedAfterDiscogsGoesOffOpensTheAlert() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            prepare: { app in
                app.handle.fakeSettings.discogsSaveOutcome.change {
                    $0 = .rejected
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try await turnDiscogsOffWhileSaving(in: settings)
                }
            }
        )
    }

    /// Saves a key, turns Discogs off while core answers, and hands on the
    /// refusal.
    private func turnDiscogsOffWhileSaving(
        in settings: SettingsInteractionWindow
    ) async throws {
        let field = try settings.control("API key", role: kAXTextFieldRole)
        try settings.type("refused-key", into: field)
        try await settings.settled()
        let save = try settings.control("Save", role: kAXButtonRole)
        settings.app.line.hold(call: "saveDiscogsToken")
        try await settings.interact(
            .settings(.turnOffDiscogsWhileSavingKey),
            calls: [
                RecordedCall("saveDiscogsToken", "refused-key"),
                RecordedCall(
                    "setMetadataSourceEnabled",
                    "discogs, official, false"
                ),
            ]
        ) {
            try settings.click(save)
            try await settings.settled("the key to be saved") {
                !settings.screen.calls("saveDiscogsToken").isEmpty
            }
            try settings.click(
                settings.control("Search Discogs", role: kAXCheckBoxRole)
            )
            try await settings.settled("the key field to leave") {
                try !settings.nodes()
                    .contains { $0.controlName == "API key" }
            }
            #expect(
                settings.app.line.handOnHeld(call: "saveDiscogsToken"),
                "Turning Discogs off ended the save"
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
                    .settings(.rejectSettingsDiscogsKey),
                    shows: "Invalid key",
                    in: settings
                )
            }
        )
    }

    @Test("A library with no Discogs key shows the empty key field")
    func aLibraryWithNoKeyShowsTheEmptyField() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
            try settings.expectSwitch("Search Discogs", on: true)
            let field = try settings.control("API key", role: kAXTextFieldRole)
            #expect(field.enabled)
            let drawn = try #require(
                SnapshotTestSupport.descendants(of: settings.host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.accessibilityLabel() == "API key" }
            )
            #expect(drawn.stringValue.isEmpty)
            #expect(
                drawn.placeholderAttributedString?.string
                    == "Your free Discogs key"
            )
            #expect(
                try !settings.control("Save", role: kAXButtonRole).enabled
            )
        }
    }

    @Test("Cancel on the question about turning Discogs off keeps it on")
    func cancellingTurnOffKeepsDiscogsOn() async throws {
        try await SettingsInteractionWindow.open(
            .import,
            config: configWithSavedKey,
            prepare: seedSavedKey
        ) { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Search Discogs", role: kAXCheckBoxRole)
                )
                try await settings.settled()
                let sheet = try #require(settings.window.attachedSheet)
                let cancel = try settings.control(
                    "Cancel",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .settings(.cancelDisableSettingsDiscogs)
                ) {
                    try settings.click(cancel, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    try settings.expectSwitch("Search Discogs", on: true)
                }
            }
        }
    }

    /// The read of the stored key starts a check, which takes the place of the
    /// one Check now started while the read had not answered.
    @Test("Check now pressed while the key is read ends its spinner")
    func checkNowWhileTheKeyIsReadEndsItsSpinner() async throws {
        var config = configWithSavedKey
        config.discogsTokenStatus = .unvalidated
        try await SettingsInteractionWindow.open(
            .import,
            config: config,
            prepare: { app in
                seedSavedKey(app)
                app.line.hold(call: "getDiscogsToken")
            },
            body: { settings in
                let line = settings.app.line
                // The app asked once as it opened the library.
                line.hold(call: "revalidateDiscogsToken")
                let asked = settings.screen.calls("revalidateDiscogsToken")
                    .count
                let check = try settings.control(
                    "Check now",
                    role: kAXButtonRole
                )
                let spinner = "Checking the key with Discogs…"
                try await settings.interact(
                    .settings(.checkSettingsDiscogsKeyWhileReading),
                    calls: [RecordedCall("revalidateDiscogsToken")]
                ) {
                    try settings.click(check)
                } check: {
                    try settings.expectText(spinner)
                }
                #expect(line.handOnHeld(call: "getDiscogsToken"))
                try await settings.settled("the read's check to ask") {
                    settings.screen.calls("revalidateDiscogsToken").count
                        == asked + 2
                }
                line.release(call: "revalidateDiscogsToken")
                try await settings.settled()
                let words = try settings.nodes().compactMap(\.textWords)
                #expect(!words.contains(spinner), "\(words)")
                #expect(
                    try settings.control("Check now", role: kAXButtonRole)
                        .enabled
                )
            }
        )
    }

    @Test("A screen reader reads the pane's controls from top to bottom")
    func thePaneReadsItsControlsInOrder() async throws {
        var config = MacSettingsSourceTests.mirrored()
        config.discogsTokenStatus = .valid
        try await SettingsInteractionWindow.open(
            .import,
            config: config,
            seed: cloudSeed,
            prepare: seedSavedKey
        ) { settings in
            let roles = [
                kAXCheckBoxRole, kAXButtonRole, kAXPopUpButtonRole,
            ]
            let controls = try settings.nodes()
                .filter { roles.contains($0.role) }
                .compactMap(\.controlName)
                .drop { $0 != "Identify automatically" }
            #expect(
                Array(controls) == [
                    "Identify automatically",
                    "Move bae mirror, MusicBrainz",
                    "bae mirror, MusicBrainz",
                    "Move musicbrainz.org, MusicBrainz",
                    "musicbrainz.org, MusicBrainz",
                    "Move bae mirror, Discogs",
                    "bae mirror, Discogs",
                    "Move discogs.com, Discogs",
                    "discogs.com, Discogs",
                    "Import automatically when identified",
                    "Import to",
                ]
            )
        }
    }

    @Test("VoiceOver reads each word of the paragraphs under the box once")
    func aScreenReaderReadsEachWordOfTheParagraphsOnce() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
            let nodes = try settings.nodes()
            let paragraphs = [
                "MusicBrainz is an open music database that anyone can add to and edit. It needs no account or key.",
                "Discogs is a music database with detailed release info. To connect, get your free API key. bae keeps your key in this Mac’s keychain.",
            ]
            let linked = nodes.compactMap(\.textWords)
                .filter { paragraphs.contains($0) }
            #expect(linked == paragraphs)
            // Each link is an element inside its paragraph's, not beside it,
            // where its words would be read again.
            let links = nodes.filter {
                $0.role == NSAccessibility.Role.link.rawValue
            }
            #expect(
                links.map(\.controlName)
                    == ["MusicBrainz", "Discogs", "get your free API key"]
            )
            #expect(
                links.map { $0.parent.flatMap { nodes[$0].textWords } }
                    == [paragraphs[0], paragraphs[1], paragraphs[1]]
            )
        }
    }

    @Test("A click on a link under the Discogs sources opens its page")
    func clickingALinkOpensItsPage() async throws {
        var opened: [String] = []
        var config = MacSettingsSourceTests.mirrored()
        config.discogsTokenStatus = .valid
        try await SettingsInteractionWindow.open(
            .import,
            config: config,
            openURL: { address in
                opened.append(address.absoluteString)
                return .handled
            },
            prepare: seedSavedKey,
            body: { settings in
                try await settings.withKeyFocus {
                    try await settings.reveal(
                        "free API key",
                        role: NSAccessibility.Role.link.rawValue
                    )
                    let link = try settings.control(
                        "free API key",
                        role: NSAccessibility.Role.link.rawValue
                    )
                    try await settings.interact(
                        .settings(.openSettingsSourceLink)
                    ) {
                        try settings.click(link)
                    } check: {
                        #expect(opened == [Self.keyPage])
                    }
                }
            }
        )
    }

    @Test("A click on the first letter of a wrapped link's row opens its page")
    func clickingTheFirstLetterOfAWrappedLinksRowOpensItsPage() async throws {
        // The French words of the link wrap onto the sentence's second row.
        try await withLinkedSentence(
            "Pour vous connecter, [obtenez votre clé d’API gratuite](\(Self.keyPage)).",
            direction: .leftToRight
        ) { window, nodes, opened in
            let paragraph = try #require(nodes.first { $0.textWords != nil })
            let link = try #require(
                nodes.first { $0.role == NSAccessibility.Role.link.rawValue }
            )
            #expect(link.height == paragraph.height)
            // Two points in from the start of the second of the two rows.
            try HostedInput.click(
                at: NSPoint(
                    x: paragraph.x + 2,
                    y: window.frame.height - paragraph.y
                        - paragraph.height * 0.75
                ),
                in: window
            )
            #expect(opened() == [Self.keyPage])
        }
    }

    @Test("A click on the words of a link in Hebrew opens its page")
    func aLinkInAHebrewParagraphOpensFromItsWords() async throws {
        try await expectLinkToOpen(
            "כדי להתחבר, [קבל את מפתח ה-API החינמי שלך](\(Self.keyPage)).",
            words: "קבל את מפתח ה-API החינמי שלך"
        )
    }

    @Test("A click on the words of a link in Arabic opens its page")
    func aLinkInAnArabicParagraphOpensFromItsWords() async throws {
        try await expectLinkToOpen(
            "للاتصال، [احصل على مفتاح API المجاني](\(Self.keyPage)).",
            words: "احصل على مفتاح API المجاني"
        )
    }

    private static let keyPage = "https://www.discogs.com/settings/developers"

    private func expectLinkToOpen(_ sentence: String, words: String)
        async throws
    {
        try await withLinkedSentence(sentence, direction: .rightToLeft) {
            window,
            nodes,
            opened in
            let link = try #require(
                nodes.first { $0.role == NSAccessibility.Role.link.rawValue }
            )
            #expect(link.controlName == words)
            try HostedInput.click(link, in: window)
            #expect(opened() == [Self.keyPage])
        }
    }

    /// Shows `sentence` as Import settings shows a paragraph with links, in a
    /// window of its own. `body` takes the window, its elements and the
    /// addresses opened so far.
    private func withLinkedSentence(
        _ sentence: String,
        direction: LayoutDirection,
        body: (
            NSWindow, [AccessibilityTree.Node], () -> [String]
        ) throws -> Void
    ) async throws {
        var opened: [String] = []
        let linked = MacLinkedText(try AttributedString(markdown: sentence))
            .frame(width: 280)
            .padding()
            .environment(\.layoutDirection, direction)
            .environment(
                \.openURL,
                OpenURLAction { address in
                    opened.append(address.absoluteString)
                    return .handled
                }
            )
        try await SnapshotTestSupport.withHostedWindow(
            linked,
            size: NSSize(width: 312, height: 100)
        ) { window, _ in
            let nodes =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the linked sentence"
                )
                .nodes
            try body(window, nodes, { opened })
        }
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
        config.discogsKeyNeeded = false
        config.lookupCatalogs = [BridgeLookupCatalog.musicBrainz, .discogs]
            .map {
                BridgeCatalogSources(
                    catalog: $0,
                    sources: [
                        BridgeCatalogSource(
                            service: .official,
                            availability: .on,
                            canChange: true
                        )
                    ]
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
