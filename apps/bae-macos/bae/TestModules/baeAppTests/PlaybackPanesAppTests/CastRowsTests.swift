import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The rows of a receiver list in a window of their own, as the Play on
/// popover and the Playback settings list them.
@MainActor
@Suite("Receiver rows")
struct CastRowsTests {
    @Test("a press on a found row of the popover casts to it once")
    func aPressOnAFoundRowOfThePickerCastsToItOnce() async throws {
        try await Self.listing(.picker, [Self.living, Self.den]) {
            run,
            listing in
            try run.click(centerOf: try run.control("Den receiver, UPnP"))
            try await run.settled()
            #expect(listing.casts == ["den"])
            // VoiceOver's press.
            try run.pressElement { $0 == "Den receiver, UPnP" }
            try await run.settled()
            #expect(listing.casts == ["den", "den"])
        }
    }

    @Test("a row says what it waits on, on screen and to VoiceOver")
    func aRowSaysWhatItWaitsOn() async throws {
        try await Self.listing(
            .picker,
            [Self.living, Self.den, Self.kitchen]
        ) { run, listing in
            try await Self.expectRows(
                in: run,
                listing,
                names: [
                    "Den receiver, UPnP", "Disconnect", "Kitchen, AirPlay",
                ],
                lines: ["Den receiver", "UPnP", "Kitchen", "AirPlay"]
            )
            listing.connecting = Self.connecting(Self.den)
            try await Self.expectRows(
                in: run,
                listing,
                names: [
                    "Den receiver, Connecting…", "Disconnect",
                    "Kitchen, AirPlay",
                ],
                lines: ["Den receiver", "Connecting…", "Kitchen", "AirPlay"]
            )
            listing.connecting = Self.connecting(
                Self.kitchen,
                ownerDeciding: true
            )
            try await Self.expectRows(
                in: run,
                listing,
                names: [
                    "Den receiver, UPnP", "Disconnect",
                    "Kitchen, Accept on Kitchen…",
                ],
                lines: [
                    "Den receiver", "UPnP", "Kitchen", "Accept on Kitchen…",
                ]
            )
        }
    }

    @Test("the wait shows on the row of the receiver that connects")
    func theWaitShowsOnTheRowOfItsReceiver() async throws {
        try await Self.listing(.picker, [Self.den, Self.kitchen]) {
            run,
            listing in
            listing.connecting = Self.connecting(Self.kitchen)
            try await run.settled()

            let row = try run.control("Kitchen, Connecting…").frame
            let box = NSRect(
                origin: run.inWindow(CGPoint(x: row.minX, y: row.maxY)),
                size: row.size
            )
            let spinners = try Self.spinners(run)
            let spinner = try #require(spinners.first)
            #expect(spinners.count == 1)
            let drawn = spinner.convert(spinner.bounds, to: nil)
            #expect(box.contains(drawn), "\(drawn) in \(box)")
            // The row's name says the wait, so VoiceOver reads no spinner
            // beside it.
            #expect(
                try !run.nodes()
                    .contains {
                        $0.role == NSAccessibility.Role.busyIndicator.rawValue
                            || $0.role
                                == NSAccessibility.Role.progressIndicator
                                .rawValue
                    }
            )
        }
    }

    @Test("a row of the popover that plays says so while the connection ends")
    func aReceiverThatPlaysSaysSoWhileTheConnectionEnds() async throws {
        try await Self.playingWhileConnecting(.picker) { run throws in
            #expect(
                try run.texts().map(\.text) == ["Den receiver", "Playing"]
            )
            #expect(try Self.buttonNames(run) == ["Disconnect"])
        }
    }

    @Test(
        "a row of the Playback settings that plays says so while the connection ends"
    )
    func aSettingsRowThatPlaysSaysSoWhileTheConnectionEnds() async throws {
        try await Self.playingWhileConnecting(.page) { run throws in
            #expect(
                try run.texts().map(\.text) == ["Den receiver", "Playing"]
            )
        }
    }

    @Test("Disconnect in the popover runs its action once")
    func thePickersDisconnectRunsItsActionOnce() async throws {
        try await Self.listing(.picker, [Self.living, Self.den]) {
            run,
            listing in
            try run.click(centerOf: try run.control("Disconnect"))
            try await run.settled()
            #expect(listing.disconnects == 1)
            #expect(listing.casts == [])
        }
    }

    @Test("Details has no Model line for a receiver that states none")
    func detailsLeaveOutAModelTheReceiverDoesNotState() async throws {
        try await Self.listing(.page, [Self.den]) { run, _ in
            try await run.withKeyFocus {
                let details = try await Self.openDetails(
                    of: "Den receiver",
                    in: run
                )
                let words = try Self.texts(in: details)
                #expect(
                    words == [
                        "Den receiver", "Type", "UPnP", "Address",
                        "192.0.2.1",
                    ],
                    "\(words)"
                )
            }
        }
    }

    @Test("open Details show a receiver's new name and address")
    func detailsFollowTheReceiverWhileOpen() async throws {
        try await Self.listing(.page, [Self.kitchenWithModel, Self.den]) {
            run,
            listing in
            try await run.withKeyFocus {
                let details = try await Self.openDetails(
                    of: "Kitchen",
                    in: run
                )
                let words = try Self.texts(in: details)
                #expect(
                    words == [
                        "Kitchen", "Type", "AirPlay", "Model", "Speaker 2",
                        "Address", "192.0.2.3",
                    ],
                    "\(words)"
                )
                var renamed = Self.kitchenWithModel
                renamed.receiver.name = "Pantry"
                renamed.receiver.model = nil
                renamed.receiver.address = "192.0.2.9"
                listing.receivers = [renamed, Self.den]
                try await run.settled()
                let followed = try Self.texts(in: details)
                #expect(
                    followed == [
                        "Pantry", "Type", "AirPlay", "Address", "192.0.2.9",
                    ],
                    "\(followed)"
                )
            }
        }
    }

    @Test("Details close when their receiver leaves the list")
    func detailsCloseWhenTheReceiverLeavesTheList() async throws {
        try await Self.listing(.page, [Self.kitchen, Self.den]) {
            run,
            listing in
            try await run.withKeyFocus {
                _ = try await Self.openDetails(of: "Kitchen", in: run)
                listing.receivers = [Self.den]
                try await run.settled("the details to close") {
                    run.popover == nil
                }
                #expect(
                    try run.texts().map(\.text) == ["Den receiver", "UPnP"]
                )
            }
        }
    }
}

/// The rows' receivers, and the windows that list them.
extension CastRowsTests {
    /// The words of the static texts of `popover`, in order.
    private static func texts(in popover: NSWindow) throws -> [String] {
        try AccessibilityTree.layerNodes(in: popover).compactMap(\.textWords)
    }

    /// Expects the popover's found rows to go by `names`, and the rows to
    /// show `lines` under *Living Room*. The popover names a found row by both
    /// of its lines, so the Playback settings' rows, the same views, show the
    /// lines drawn.
    private static func expectRows(
        in run: HarnessWindow,
        _ listing: Listing,
        names: [String],
        lines: [String]
    ) async throws {
        listing.place = .picker
        try await run.settled()
        let buttons = try buttonNames(run)
        #expect(buttons == names, "\(buttons)")
        listing.place = .page
        try await run.settled()
        #expect(
            try run.texts().map(\.text) == ["Living Room", "Playing"] + lines
        )
    }

    /// Connects to *Den receiver*, then lists it as the receiver playback is
    /// on before the connection ends, as the receivers' read can, and runs
    /// `check` with no spinner left on the row.
    private static func playingWhileConnecting(
        _ place: MacCastRow.Place,
        check: (HarnessWindow) throws -> Void
    ) async throws {
        try await listing(place, [den]) { run, listing in
            listing.connecting = connecting(den)
            try await run.settled()
            #expect(try spinners(run).count == 1)
            var playing = den
            playing.isCasting = true
            listing.receivers = [playing]
            try await run.settled()
            #expect(try spinners(run).isEmpty)
            try check(run)
        }
    }

    /// Lists `receivers` as `place` does, in a window of their own.
    private static func listing(
        _ place: MacCastRow.Place,
        _ receivers: [BridgeListedCastReceiver],
        _ body: (HarnessWindow, Listing) async throws -> Void
    ) async throws {
        let listing = Listing(place: place, receivers: receivers)
        try await FakeApp.with(albums: [], config: .fake()) { app in
            try await HarnessWindow.open(on: app) {
                ListedRows(listing: listing)
            } _: { run in
                try await body(run, listing)
            }
        }
    }

    /// The names of the rows' buttons, sorted.
    private static func buttonNames(_ run: HarnessWindow) throws -> [String] {
        try run.elements(of: .button).flatMap(run.names).sorted()
    }

    private static func spinners(_ run: HarnessWindow) throws -> [NSView] {
        SnapshotTestSupport
            .descendants(of: try #require(run.window.contentView))
            .filter { $0 is MacSpinner.NativeIndicator }
    }

    /// Opens the Details of the row of the receiver called `name` from the
    /// row's menu, and returns the popover.
    private static func openDetails(
        of name: String,
        in run: HarnessWindow
    ) async throws -> NSWindow {
        let title = try run.textFrame(name).midY
        let more = try #require(
            try run.elements(of: .popUpButton)
                .min {
                    abs($0.frame.midY - title) < abs($1.frame.midY - title)
                }
        )
        try await run.choose(
            "Details…",
            fromMenuAt: CGPoint(x: more.frame.midX, y: more.frame.midY)
        )
        _ = try await run.layerElement("Address")
        return try #require(run.popover)
    }

    private static func connecting(
        _ listed: BridgeListedCastReceiver,
        ownerDeciding: Bool = false
    ) -> CastStart.Connecting {
        CastStart.Connecting(
            receiver: listed.receiver,
            ownerDeciding: ownerDeciding
        )
    }

    private static func listed(
        _ id: String,
        _ name: String,
        _ kind: BridgeRendererKind,
        casting: Bool = false
    ) -> BridgeListedCastReceiver {
        BridgeListedCastReceiver(
            receiver: BridgeCastReceiver(
                id: id,
                name: name,
                kind: kind,
                model: nil,
                address: "192.0.2.1",
                takesVolume: true
            ),
            isCasting: casting
        )
    }

    private static let living = listed(
        "living",
        "Living Room",
        .cast,
        casting: true
    )
    private static let den = listed("den", "Den receiver", .dlna)
    private static let kitchen = listed("kitchen", "Kitchen", .airPlay)
    private static var kitchenWithModel: BridgeListedCastReceiver {
        var stated = kitchen
        stated.receiver.model = "Speaker 2"
        stated.receiver.address = "192.0.2.3"
        return stated
    }
}

/// What the rows under test read, which the test changes, and what they ran.
@MainActor
@Observable
private final class Listing {
    var place: MacCastRow.Place
    var receivers: [BridgeListedCastReceiver]
    var connecting: CastStart.Connecting?
    @ObservationIgnored
    var casts: [String] = []
    @ObservationIgnored
    var disconnects = 0

    init(place: MacCastRow.Place, receivers: [BridgeListedCastReceiver]) {
        self.place = place
        self.receivers = receivers
    }
}

private struct ListedRows: View {
    let listing: Listing

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacCastRows(
                place: listing.place,
                receivers: listing.receivers,
                connecting: { listing.connecting },
                onCast: { listing.casts.append($0.id) },
                onDisconnect: { listing.disconnects += 1 }
            )
        }
        .frame(width: 260)
    }
}
