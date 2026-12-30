import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §3.4: the server each catalog is asked at, which Import settings has
/// a menu of.
@MainActor
@Suite("The import settings' servers")
struct MacSettingsServerTests {
    @Test("Picking a server in a catalog's menu asks the catalog there")
    func pickingAServerAsksThere() async throws {
        try await open { settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("bae mirror", in: "Discogs server")
                try await settings.choose(
                    "discogs.com",
                    in: "Discogs server",
                    .settings(.pickSettingsServer),
                    calls: [
                        RecordedCall("setCatalogServer", "discogs, official")
                    ]
                )
                try settings.expectChoice(
                    "bae mirror",
                    in: "MusicBrainz server"
                )
                try await settings.settled("the key field to take the keyboard")
                {
                    keyField(settings)?.currentEditor() != nil
                }
            }
        }
    }

    @Test("The Discogs key's row goes with the mirror, with no question")
    func theKeyRowGoesWithTheMirror() async throws {
        let config = Self.mirrored(discogs: .official)
        try await open(config: config) { settings in
            try await settings.withKeyFocus {
                #expect(try showsKeyField(settings))
                try await settings.choose(
                    "bae mirror",
                    in: "Discogs server",
                    .settings(.pickSettingsServer),
                    calls: [
                        RecordedCall("setCatalogServer", "discogs, mirror")
                    ]
                ) {
                    try #expect(!showsKeyField(settings))
                }
                #expect(settings.window.attachedSheet == nil)
            }
        }
    }

    @Test("A key that works shows in its field, with nothing else said of it")
    func aWorkingKeyShowsInItsField() async throws {
        var config = Self.mirrored(discogs: .official)
        config.discogsTokenStatus = .valid
        config.discogsKeyNeeded = false
        try await open(
            config: config,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try await settings.settled("the key to be read") {
                    keyField(settings)?.stringValue == "fixture-key"
                }
                let words = try settings.nodes().compactMap(\.textWords)
                #expect(!words.contains("Key saved"))
                #expect(!words.contains("Key not checked"))
                #expect(!words.contains("Invalid key"))
                #expect(!words.contains("Checking the key with Discogs…"))
                // The app asked once as it opened the library.
                #expect(
                    settings.screen.calls("revalidateDiscogsToken").count == 1
                )
                #expect(
                    try settings.control("Save", role: kAXButtonRole).enabled
                )
            }
        )
    }

    @Test("A working key is replaced from its field")
    func aWorkingKeyIsReplacedFromItsField() async throws {
        var config = Self.mirrored(discogs: .official)
        config.discogsTokenStatus = .valid
        config.discogsKeyNeeded = false
        try await open(
            config: config,
            prepare: { app in
                app.handle.fakeSettings.discogsToken.change {
                    $0 = "fixture-key"
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    try await settings.settled("the key to be read") {
                        keyField(settings)?.stringValue == "fixture-key"
                    }
                    let field = try settings.control(
                        "Discogs key",
                        role: kAXTextFieldRole
                    )
                    try settings.type("another-key", into: field)
                    try await settings.settled()
                    let save = try settings.control("Save", role: kAXButtonRole)
                    try await settings.interactHolding(
                        .settings(.saveSettingsDiscogsKey),
                        call: RecordedCall("saveDiscogsToken", "another-key")
                    ) {
                        try settings.click(save)
                    } whileHeld: { () throws in
                        try settings.expectText(
                            "Checking the key with Discogs…"
                        )
                    } check: {
                        #expect(
                            keyField(settings)?.stringValue == "another-key"
                        )
                        let words = try settings.nodes().compactMap(\.textWords)
                        #expect(!words.contains("Key not checked"))
                        #expect(!words.contains("Invalid key"))
                    }
                }
            }
        )
    }

    @Test("A menu shows the pick while bae writes it")
    func aMenuShowsThePickBeingWritten() async throws {
        try await open { settings in
            try await settings.withKeyFocus {
                let line = settings.app.line
                line.hold(call: "setCatalogServer")
                let menu = try settings.control(
                    "Discogs server",
                    role: kAXPopUpButtonRole
                )
                try settings.click(menu)
                try await Wait.untilSettled(
                    "the Discogs server menu to open",
                    window: settings.window,
                    fake: line
                ) { OpenMenu.line("discogs.com") != nil }
                try OpenMenu.press("discogs.com")
                try await settings.settled()
                try settings.expectChoice("discogs.com", in: "Discogs server")
                line.release(call: "setCatalogServer")
                try await settings.settled()
                try settings.expectChoice("discogs.com", in: "Discogs server")
            }
        }
    }

    @Test("A key not checked is checked once the pick of discogs.com is stored")
    func aKeyNotCheckedIsCheckedOnceThePickIsStored() async throws {
        var config = Self.mirrored()
        config.discogsTokenStatus = .unvalidated
        config.discogsKeyNeeded = false
        try await open(config: config) { settings in
            try await settings.withKeyFocus {
                let line = settings.app.line
                // The app asked once as it opened the library.
                let asked = settings.screen.calls("revalidateDiscogsToken")
                    .count
                line.hold(call: "setCatalogServer")
                let menu = try settings.control(
                    "Discogs server",
                    role: kAXPopUpButtonRole
                )
                try settings.click(menu)
                try await Wait.untilSettled(
                    "the Discogs server menu to open",
                    window: settings.window,
                    fake: line
                ) { OpenMenu.line("discogs.com") != nil }
                try OpenMenu.press("discogs.com")
                try await settings.settled()
                #expect(
                    settings.screen.calls("revalidateDiscogsToken").count
                        == asked
                )
                line.release(call: "setCatalogServer")
                try await settings.settled("the key to be checked") {
                    settings.screen.calls("revalidateDiscogsToken").count
                        == asked + 1
                }
            }
        }
    }

    @Test("A build with no mirrors has one switch for each catalog")
    func aBuildWithNoMirrorsShowsNoMirror() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
            try settings.expectSwitch("Search MusicBrainz", on: true)
            try settings.expectSwitch("Search Discogs", on: true)
            let names = try settings.nodes().compactMap(\.controlName)
            #expect(!names.contains("MusicBrainz server"))
            #expect(!names.contains("Discogs server"))
        }
    }
}

extension MacSettingsServerTests {
    /// Opens Import settings of a build with mirrors.
    private func open(
        config: BridgeConfig? = nil,
        prepare: (FakeApp) -> Void = { _ in },
        body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .import,
            config: config ?? Self.mirrored(),
            prepare: prepare,
            body: body
        )
    }

    /// The settings of a build with mirrors, which asks MusicBrainz's mirror
    /// and Discogs at `discogs`. The library has no Discogs key.
    static func mirrored(discogs: BridgeCatalogServer = .mirror)
        -> BridgeConfig
    {
        var config = BridgeConfig.fake()
        config.lookupCatalogs = [
            BridgeLookupCatalogSetting(
                catalog: .musicBrainz,
                server: .mirror,
                canSwitch: true
            ),
            BridgeLookupCatalogSetting(
                catalog: .discogs,
                server: discogs,
                canSwitch: true
            ),
        ]
        config.hasMirrors = true
        config.discogsKeyNeeded = discogs == .official
        return config
    }

    private func keyField(_ settings: SettingsInteractionWindow)
        -> NSTextField?
    {
        SnapshotTestSupport.descendants(of: settings.host)
            .compactMap { $0 as? NSTextField }
            .first { $0.accessibilityLabel() == "Discogs key" && $0.isEditable }
    }

    private func showsKeyField(_ settings: SettingsInteractionWindow) throws
        -> Bool
    {
        try settings.nodes()
            .contains {
                $0.role == kAXTextFieldRole && $0.controlName == "Discogs key"
            }
    }
}
