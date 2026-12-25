import AppKit
import BaeKit
import FakeCore
import Testing

@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Play on button and its popover in the now playing bar.
@MainActor
@Suite("Play on popover")
struct CastPopoverTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("removing the button with its popover open ends the search once")
    func aRemovedButtonEndsTheSearchOnce() async throws {
        try await Self.picker { run, line, mark in
            // Casting turned off elsewhere takes the button from the bar.
            run.handle.fakeSettings.changeConfig { $0.castEnabled = false }
            try await run.settled("the popover to close") {
                run.popover == nil
            }
            #expect(try run.element(named: "Play on…", as: .button) == nil)
            #expect(
                Self.commands(line, since: mark)
                    == [Self.search, Self.searchEnd]
            )
        }
    }

    @Test("closing the popover leaves the cast connecting")
    func closingThePopoverLeavesTheCastConnecting() async throws {
        try await Self.picker { run, line, mark in
            line.hold(call: "castTo")
            try run.press(try await run.layerElement(Self.row))
            try await run.settled()
            try await run.checkPlaybackInteraction(
                .castPicker(.pressEscape),
                on: line
            ) {
                try run.key(.escape)
            } shows: {
                #expect(run.popover == nil)
            }
            #expect(
                Self.commands(line, since: mark)
                    == [Self.search, Self.cast, Self.searchEnd]
            )

            // The cast goes on: a popover opened now says so, and stays open
            // as it connects, since it is not the one that began it.
            try await run.pressAndRelease(
                at: try run.middle(of: "Play on…")
            )
            _ = try await run.layerElement("Test Room, Connecting…")
            #expect(line.handOnHeld(call: "castTo"))
            _ = try await run.layerElement("Disconnect")
        }
    }

    @Test("Disconnect stops the cast and closes the popover")
    func disconnectStopsTheCastAndClosesThePopover() async throws {
        try await Self.picker(casting: true) { run, line, mark in
            let disconnect = try await run.layerControl(
                named: "Disconnect",
                "the popover's Disconnect button"
            )
            try await run.checkPlaybackInteraction(
                .castPicker(.disconnect),
                on: line
            ) {
                try run.press(disconnect)
            } shows: {
                #expect(run.popover == nil)
            }
            #expect(
                Self.commands(line, since: mark) == [
                    Self.search, RecordedCall("stopCasting"), Self.searchEnd,
                ]
            )
        }
    }

    @Test("the popover closes once its cast connects")
    func thePopoverClosesOnceItsCastConnects() async throws {
        try await Self.picker { run, line, mark in
            line.hold(call: "castTo")
            let receiver = try await run.layerElement(Self.row)
            try await run.checkPlaybackInteraction(
                .castPicker(.playOnReceiver),
                on: line
            ) {
                try run.press(receiver)
                try await run.settled()
                #expect(run.popover != nil, "open while the cast connects")
                #expect(line.handOnHeld(call: "castTo"))
            } shows: {
                #expect(run.popover == nil)
            }
            #expect(
                Self.commands(line, since: mark)
                    == [Self.search, Self.cast, Self.searchEnd]
            )
        }
    }

    @Test("the popover says why the last receiver stopped")
    func thePopoverSaysWhyTheLastReceiverStopped() async throws {
        try await Fixture.open(castEnabled: true) { playback, run, line in
            playback.owePlaybackValues(
                BridgePlaybackValues(
                    state: .stopped,
                    volume: 1,
                    isMuted: false,
                    remote: .ended(
                        device: Self.receiver,
                        detail: "The connection was reset"
                    ),
                    failure: nil
                )
            )
            try await run.settled()
            // The popover and the alert take the Mac's key focus.
            try await run.withKeyFocus {
                try await run.pressAndRelease(
                    at: try run.middle(of: "Play on…")
                )
                let details = try await run.layerControl(
                    named: "Details",
                    "the popover's Details button"
                )
                #expect(
                    try run.layerWords(in: details.window)
                        .contains { $0.contains("Test Room") }
                )
                try await run.checkPlaybackInteraction(
                    .castPicker(.openFailureDetails),
                    on: line
                ) {
                    try run.press(details)
                } shows: {
                    let ok = try await run.layerControl(
                        named: "OK",
                        "the alert of the causes"
                    )
                    #expect(
                        try run.alertWords(in: ok.window)
                            .contains("The connection was reset")
                    )
                }
            }
        }
    }

    private static let receiver = BridgeCastReceiver(
        id: "receiver",
        name: "Test Room",
        kind: .cast,
        model: "Test Model",
        address: "192.0.2.27",
        takesVolume: true
    )
    /// The name of the receiver's row while bae doesn't connect to it.
    private static let row = "Test Room, Chromecast"
    private static let search = RecordedCall("startCastDiscovery", "picker")
    private static let searchEnd = RecordedCall("stopCastDiscovery", "picker")
    private static let cast = RecordedCall("castTo", receiver.id)

    /// The commands the app has sent core since the `mark`th call.
    private static func commands(_ line: OwedAnswers, since mark: Int)
        -> [RecordedCall]
    {
        line.calls.all.dropFirst(mark)
            .filter { FakePlayback.commandNames.contains($0.name) }
    }

    /// Opens Play on, has core find the receiver, which plays when `casting`,
    /// and runs `body` with the mark of the calls before it opened.
    private static func picker(
        casting: Bool = false,
        _ body: (HarnessWindow, OwedAnswers, Int) async throws -> Void
    ) async throws {
        try await Fixture.open(castEnabled: true) { playback, run, line in
            // The picker takes the Mac's key focus.
            try await run.withKeyFocus {
                let mark = line.calls.all.count
                try await run.pressAndRelease(
                    at: try run.middle(of: "Play on…")
                )
                _ = try await run.layerElement("No receivers found")
                playback.findCastReceivers([
                    BridgeListedCastReceiver(
                        receiver: receiver,
                        isCasting: casting
                    )
                ])
                _ = try await run.layerElement(casting ? "Disconnect" : row)
                try await body(run, line, mark)
            }
        }
    }
}
