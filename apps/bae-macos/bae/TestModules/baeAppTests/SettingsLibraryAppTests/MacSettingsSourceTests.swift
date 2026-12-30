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

/// Spec, §3.4: each catalog's sources in Import settings, which the person
/// reorders and switches on and off.
@MainActor
@Suite("The import settings' sources")
struct MacSettingsSourceTests {
    private static let mirrorFirst = ["bae mirror", "musicbrainz.org"]
    private static let officialFirst = ["musicbrainz.org", "bae mirror"]

    @Test("Dragging a source onto the other row asks that source first")
    func draggingASourceAsksItFirst() async throws {
        try await open { settings in
            let target = try grip("bae mirror", in: settings)
            let dragged = FakeDrag(
                payload: "musicbrainz.org",
                type: NSPasteboard.PasteboardType(
                    MacSourceDrag.type(
                        catalog: .musicBrainz,
                        service: .official
                    )
                    .identifier
                ),
                operations: [.move],
                at: HostedInput.point(
                    of: target,
                    in: settings.window,
                    xOffset: 0
                )
            )
            try await settings.interact(
                .settings(.dragSettingsSource),
                calls: [
                    RecordedCall(
                        "setMetadataSourceFirst",
                        "musicBrainz, official"
                    )
                ]
            ) {
                try dragged.drop(in: settings.window)
            } check: {
                try #expect(order(in: settings) == Self.officialFirst)
            }
        }
    }

    @Test("The up arrow on a source's grip asks it first")
    func theUpArrowAsksASourceFirst() async throws {
        try await open { settings in
            try await withKeyboard(in: settings) {
                try await focusGrip("musicbrainz.org", in: settings)
                try await settings.interact(
                    .settings(.pressSettingsSourceArrowKey),
                    calls: [
                        RecordedCall(
                            "setMetadataSourceFirst",
                            "musicBrainz, official"
                        )
                    ]
                ) {
                    try HostedInput.keyDown(.upArrow, in: settings.window)
                } check: {
                    try #expect(order(in: settings) == Self.officialFirst)
                }
            }
        }
    }

    @Test("The accessibility action Move down asks the other source first")
    func theMoveDownActionAsksTheOtherSourceFirst() async throws {
        try await open { settings in
            let action = try #require(
                customActions(ofGrip: "bae mirror", in: settings)
                    .first { $0.name == "Move down" }
            )
            let perform = try #require(action.handler)
            try await settings.interact(
                .settings(.moveSettingsSourceByAction),
                calls: [
                    RecordedCall(
                        "setMetadataSourceFirst",
                        "musicBrainz, official"
                    )
                ]
            ) {
                #expect(perform())
            } check: {
                try #expect(order(in: settings) == Self.officialFirst)
            }
        }
    }

    @Test(
        "A moved source stays while bae writes, and goes back when that fails"
    )
    func aFailedOrderWritePutsTheSourcesBack() async throws {
        let refused = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test failure"
        )
        try await open(
            prepare: { app in
                app.handle.fakeSettings.sourceOrderWriteError.change {
                    $0 = refused
                }
            },
            body: { settings in
                try await withKeyboard(in: settings) {
                    try await focusGrip("musicbrainz.org", in: settings)
                    try await settings.interactHolding(
                        .settings(.refuseSettingsSourceOrder),
                        call: RecordedCall(
                            "setMetadataSourceFirst",
                            "musicBrainz, official"
                        )
                    ) {
                        try HostedInput.keyDown(.upArrow, in: settings.window)
                    } whileHeld: { () throws in
                        try #expect(order(in: settings) == Self.officialFirst)
                    } check: {
                        try #expect(order(in: settings) == Self.mirrorFirst)
                        let alert = try #require(settings.window.attachedSheet)
                        try settings.expectLabel(
                            containing: try #require(DisplayError(refused))
                                .line,
                            in: alert
                        )
                    }
                }
            }
        )
    }

    @Test("The switch of the last source that can be asked does not move")
    func theLastSourcesSwitchDoesNotMove() async throws {
        let config = Self.mirrored(on: [(.musicBrainz, .mirror)])
        try await open(config: config) { settings in
            let last = try settings.expectSwitch(
                "bae mirror, MusicBrainz",
                on: true
            )
            #expect(!last.enabled)
            #expect(
                try settings.expectSwitch("bae mirror, Discogs", on: false)
                    .enabled
            )
            try await settings.interact(
                .settings(.pressLastSettingsSource)
            ) {
                try settings.click(last)
            } check: {
                try settings.expectSwitch("bae mirror, MusicBrainz", on: true)
            }
        }
    }

    @Test("The Discogs key field goes and comes with discogs.com")
    func theKeyFieldGoesAndComesWithDiscogsCom() async throws {
        try await open { settings in
            _ = try settings.control("API key", role: kAXTextFieldRole)
            try await settings.changeSwitch(
                "discogs.com, Discogs",
                to: false,
                .settings(.turnOffSettingsSource),
                calls: [
                    RecordedCall(
                        "setMetadataSourceEnabled",
                        "discogs, official, false"
                    )
                ]
            ) {
                try #expect(!showsKeyField(settings))
            }
            try await settings.changeSwitch(
                "discogs.com, Discogs",
                to: true,
                .settings(.turnOnSettingsSource),
                calls: [
                    RecordedCall(
                        "setMetadataSourceEnabled",
                        "discogs, official, true"
                    ),
                    RecordedCall("revalidateDiscogsToken"),
                ]
            ) {
                try #expect(showsKeyField(settings))
            }
        }
    }

    @Test("Turning off discogs.com with a saved key asks before deleting it")
    func turningOffDiscogsComWithAKeyAsksFirst() async throws {
        var config = Self.mirrored()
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
                    let toggle = try settings.control(
                        "discogs.com, Discogs",
                        role: kAXCheckBoxRole
                    )
                    try await settings.interact(
                        .settings(.askToDisableSettingsDiscogs)
                    ) {
                        try settings.click(toggle)
                    } check: {
                        let sheet = try #require(settings.window.attachedSheet)
                        try settings.expectText(
                            "Turn off discogs.com?",
                            in: sheet
                        )
                    }
                }
            }
        )
    }

    @Test("A build with no mirrors has one switch for each catalog")
    func aBuildWithNoMirrorsShowsNoMirror() async throws {
        try await SettingsInteractionWindow.open(.import) { settings in
            try settings.expectSwitch("Search MusicBrainz", on: true)
            try settings.expectSwitch("Search Discogs", on: true)
            let names = try settings.nodes().compactMap(\.controlName)
            #expect(!names.contains { $0.hasPrefix("bae mirror") })
            #expect(!names.contains { $0.hasPrefix("Move ") })
        }
    }

}

extension MacSettingsSourceTests {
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

    /// The settings of a build with mirrors, which asks each catalog's mirror
    /// first, with the sources in `on` switched on. discogs.com has no key.
    static func mirrored(
        on: [(BridgeLookupCatalog, BridgeCatalogService)] = [
            (.musicBrainz, .mirror), (.musicBrainz, .official),
            (.discogs, .mirror), (.discogs, .official),
        ]
    ) -> BridgeConfig {
        var config = BridgeConfig.fake()
        let catalogs: [BridgeLookupCatalog] = [.musicBrainz, .discogs]
        let services: [BridgeCatalogService] = [.mirror, .official]
        config.lookupCatalogs = catalogs.map { catalog in
            BridgeCatalogSources(
                catalog: catalog,
                sources: services.map { service in
                    let isOn = on.contains { $0 == (catalog, service) }
                    let needsKey = catalog == .discogs && service == .official
                    return BridgeCatalogSource(
                        service: service,
                        availability: !isOn
                            ? .off : needsKey ? .notConfigured : .on,
                        canChange: !(isOn && on.count == 1)
                    )
                }
            )
        }
        config.hasMirrors = true
        return config
    }

    /// The names of the MusicBrainz sources as their grips read, top first.
    private func order(in settings: SettingsInteractionWindow) throws
        -> [String]
    {
        let prefix = "Move "
        let suffix = ", MusicBrainz"
        return try settings.nodes()
            .filter { $0.role == kAXButtonRole }
            .compactMap(\.controlName)
            .filter { $0.hasPrefix(prefix) && $0.hasSuffix(suffix) }
            .map { String($0.dropFirst(prefix.count).dropLast(suffix.count)) }
    }

    /// The grip of the MusicBrainz source `name`.
    private func grip(_ name: String, in settings: SettingsInteractionWindow)
        throws -> AccessibilityTree.Node
    {
        try settings.control("Move \(name), MusicBrainz", role: kAXButtonRole)
    }

    /// Runs `body` as a person with keyboard navigation on uses the window.
    private func withKeyboard(
        in settings: SettingsInteractionWindow,
        _ body: () async throws -> Void
    ) async throws {
        try await settings.withKeyFocus {
            try await SnapshotTestSupport.withKeyboardNavigation(
                in: settings.window,
                body
            )
        }
    }

    /// Tabs until the grip of the MusicBrainz source `name` has the keyboard.
    private func focusGrip(
        _ name: String,
        in settings: SettingsInteractionWindow
    ) async throws {
        let wanted = "\(kAXButtonRole) Move \(name), MusicBrainz"
        var walk: [[String]] = []
        for _ in 0..<30 {
            try settings.screen.key(.tab)
            try await settings.settled()
            let focused = try AccessibilityTree.focusedControls(
                in: settings.window,
                subject: "Settings"
            )
            if focused.contains(wanted) { return }
            walk.append(focused)
        }
        Issue.record("Tab never reached \(wanted): \(walk)")
    }

    private func showsKeyField(_ settings: SettingsInteractionWindow) throws
        -> Bool
    {
        try settings.nodes()
            .contains {
                $0.role == kAXTextFieldRole && $0.controlName == "API key"
            }
    }

    /// The custom actions of the grip of the MusicBrainz source `name`.
    private func customActions(
        ofGrip name: String,
        in settings: SettingsInteractionWindow
    ) throws -> [NSAccessibilityCustomAction] {
        let grip = try #require(
            settings.screen.processElements(of: .button)
                .first { $0.names.contains("Move \(name), MusicBrainz") }
        )
        return try #require(
            grip.object.value(forKey: "accessibilityCustomActions")
                as? [NSAccessibilityCustomAction]
        )
    }
}
