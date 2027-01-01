import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.5, *The Sync page on the computer that keeps the library* and *on
/// the library's other devices*.
extension SyncPageInteractionTests {
    @Test("The Mac that keeps the library shows where devices connect")
    func theKeepingMacShowsWhereDevicesConnect() async throws {
        try await Self.openKept { settings in
            try settings.expectText("Kept on this Mac")
            try settings.expectText("Devices connect at")
            try settings.expectText("192.0.2.25:4610")
            let words = try Self.words(settings)
            #expect(!words.contains("Transfers"))
            #expect(words.contains("Library"))
        }
    }

    @Test("A network chosen under Available on is the one core serves on")
    func aChosenNetworkReachesCore() async throws {
        try await Self.openKept { settings in
            try await settings.withKeyFocus {
                try await settings.choose(
                    "Every network",
                    in: "Available on",
                    .syncPage(.changeServedNetwork),
                    calls: [RecordedCall("setServedNetwork", "every")]
                )
            }
        }
    }

    @Test("A submitted port is the one core listens on")
    func aSubmittedPortReachesCore() async throws {
        try await Self.openKept { settings in
            try await settings.withKeyFocus {
                try await settings.fill("4700", in: "Port")
                try await settings.interact(
                    .syncPage(.changeServingPort),
                    calls: [RecordedCall("setServingPort", "4700")]
                ) {
                    try settings.screen.key(.return)
                } check: {
                    try settings.expectField("Port", shows: "4700")
                }
            }
        }
    }

    @Test(
        "A number that is no port says which ones are, until the old one is back"
    )
    func aNumberThatIsNoPortSaysWhichAre() async throws {
        try await Self.openKept { settings in
            try await settings.withKeyFocus {
                let rule = "Use a number from 1 to 65535"
                try await settings.fill("70000", in: "Port")
                try await settings.interact(.syncPage(.refuseServingPort)) {
                    try settings.screen.key(.return)
                } check: {
                    try settings.expectText(rule)
                }
                try await settings.enter("4610", in: "Port")
                try await settings.settled("the rule to leave") {
                    try !Self.words(settings).contains(rule)
                }
                #expect(
                    !settings.app.line.calls.all
                        .contains { $0.name == "setServingPort" }
                )
            }
        }
    }

    @Test("An external address that is none says what one looks like")
    func textThatIsNoAddressSaysSo() async throws {
        try await Self.openKept { settings in
            settings.app.handle.fakeSync.externalAddressOutcome.change {
                $0 = .notAnAddress
            }
            try await settings.withKeyFocus {
                let advice =
                    "Enter an address such as music.example.com or 203.0.113.5:4610."
                try await settings.fill("my house", in: "External address")
                try await settings.interact(
                    .syncPage(.refuseExternalAddress),
                    calls: [RecordedCall("setExternalAddress", "my house")]
                ) {
                    try settings.screen.key(.return)
                } check: {
                    try settings.expectText(advice)
                    try settings.expectField(
                        "External address",
                        shows: "my house"
                    )
                }
                // The person puts back what core has: nothing is sent, and
                // nothing is wrong any more.
                try await settings.enter("", in: "External address")
                try await settings.settled("the advice to leave") {
                    try !Self.words(settings).contains(advice)
                }
            }
        }
    }

    @Test("An external address that core saves stays in its field")
    func anExternalAddressIsSaved() async throws {
        try await Self.openKept { settings in
            try await settings.withKeyFocus {
                try await settings.fill(
                    "music.example.com",
                    in: "External address"
                )
                try await settings.interact(
                    .syncPage(.changeExternalAddress),
                    calls: [
                        RecordedCall("setExternalAddress", "music.example.com")
                    ]
                ) {
                    try settings.screen.key(.return)
                } check: {
                    try settings.expectText("For devices away from home")
                    try settings.expectField(
                        "External address",
                        shows: "music.example.com"
                    )
                }
            }
        }
    }

    @Test("Retry under a failure to listen asks core to try again")
    func retryTriesToListenAgain() async throws {
        let failed = BridgeServing.notRunning(
            reason: .failed(detail: "no sockets left")
        )
        try await Self.openKept(.fake(failed)) { settings in
            try settings.expectText("bae could not start listening for devices")
            let retry = try settings.control("Retry", role: kAXButtonRole)
            try await settings.interact(
                .syncPage(.retryServing),
                calls: [RecordedCall("retryServing")]
            ) {
                try settings.click(retry)
            } check: {
                try settings.expectText(
                    "bae could not start listening for devices"
                )
            }
        }
    }

    /// Core reads again by itself, so the notice offers no Retry.
    @Test("A library whose place could not be read says no device can connect")
    func anUnreadablePlaceSaysThatBaeDoesNotListen() async throws {
        try await Self.openKept(.unknown(detail: "the read broke")) {
            settings in
            try settings.expectText("bae could not start listening for devices")
            let words = try Self.words(settings)
            #expect(words.contains("Details"))
            #expect(!words.contains("Retry"))
            #expect(!words.contains("Kept on this Mac"))
        }
    }

    @Test("A setup that makes this Mac keep the library closes Transfers")
    func keepingTheLibraryClosesTransfers() async throws {
        try await SettingsInteractionWindow.open(
            .transfers,
            seed: .withStorage(nil),
            restoreCode: .fake
        ) { settings in
            settings.app.handle.fakeSettings.deliverRecordedStorage(.keptHere)
            try await settings.settled("the window to leave Transfers") {
                let words = try Self.words(settings)
                return !words.contains("Transfers")
                    && words.contains("Show in Finder")
            }
        }
    }

    @Test(
        "Another Mac says how it reaches the computer that keeps the library",
        arguments: [
            (BridgeComputerRoute.localNetwork, "On your local network"),
            (.internet, "Over the internet"),
        ]
    )
    func anotherMacSaysHowItConnects(
        route: BridgeComputerRoute,
        words: String
    ) async throws {
        let computer = "Ana’s Mac"
        try await Self.open(
            storage: .kept(on: computer)
        ) { settings in
            @MainActor
            func deliver(_ route: BridgeComputerRoute?) {
                var status = Self.status(.fixtureSynced)
                status.cloudHome = .keptOn(computer: computer, route: route)
                settings.app.handle.deliverSyncStatus(status)
            }
            deliver(route)
            try await settings.settled("the connection to show") {
                try Self.words(settings).contains(words)
            }
            try settings.expectText("Kept on Ana’s Mac")

            deliver(nil)
            try await settings.settled("the connection to leave") {
                try !Self.words(settings).contains(words)
            }
            #expect(try !Self.words(settings).contains("Kept on Ana’s Mac"))
        }
    }
}

extension SyncPageInteractionTests {
    /// The Sync page on the Mac that keeps the library, as `kept` says.
    private static func openKept(
        _ kept: BridgeKeptLibrary = .fake(),
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await open(storage: .keptHere, kept: kept, body)
    }
}

extension BridgeKeptLibrary {
    /// A library that this Mac keeps, with one network, chosen and serving.
    fileprivate static func fake(
        _ serving: BridgeServing = .running(
            addresses: [
                BridgeConnectAddress(
                    address: "192.0.2.25:4610",
                    interface: "enp3s0"
                )
            ]
        )
    ) -> BridgeKeptLibrary {
        .here(
            kept: BridgeKeptHere(
                network: .interface(interface: "enp3s0"),
                port: 4610,
                external: nil,
                networks: [
                    BridgeNetworkChoice(
                        interface: "enp3s0",
                        address: "192.0.2.25"
                    )
                ],
                serving: serving,
                discovery: .announced
            )
        )
    }
}

extension BridgeRecordedStorage {
    fileprivate static let keptHere = BridgeRecordedStorage(
        location: .ownComputer(computer: nil),
        access: .keepingComputer
    )

    fileprivate static func kept(on computer: String) -> BridgeRecordedStorage {
        BridgeRecordedStorage(
            location: .ownComputer(computer: computer),
            access: .keepingComputer
        )
    }
}

extension SettingsInteractionWindow {
    /// Types `text` over what the field called `name` has, and presses Return.
    fileprivate func enter(_ text: String, in name: String) async throws {
        try await fill(text, in: name)
        try screen.key(.return)
        try await settled()
    }

    /// Types `text` over what the field called `name` has.
    fileprivate func fill(_ text: String, in name: String) async throws {
        let field = try control(name, role: kAXTextFieldRole)
        if text.isEmpty {
            try type("x", into: field)
            try screen.key(.delete)
        }
        else {
            try type(text, into: field)
        }
        try await settled()
    }

    fileprivate func expectField(_ name: String, shows text: String) throws {
        let field = try control(name, role: kAXTextFieldRole)
        guard case .text(let shown) = field.value else {
            Issue.record("The \(name) field has no value")
            return
        }
        #expect(shown == text)
    }
}
