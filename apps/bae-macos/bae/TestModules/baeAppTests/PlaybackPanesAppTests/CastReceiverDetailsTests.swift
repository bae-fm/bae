import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A receiver's Details popover in the Playback settings.
@MainActor
@Suite("Receiver details")
struct CastReceiverDetailsTests {
    /// A receiver states its own model, with no length limit.
    @Test("a long model wraps beside its row's name, inside the popover")
    func aLongModelIsShownWhole() async throws {
        let model =
            "Bluewater Reference Network Audio Player and Streaming Amplifier, Second Edition"
        #expect(model.count == 80)
        try await SnapshotTestSupport.withHostedWindow(
            CastReceiverDetails(
                receiver: BridgeCastReceiver(
                    id: "receiver",
                    name: "Test Room",
                    kind: .cast,
                    model: model,
                    address: "192.0.2.27",
                    takesVolume: true
                )
            ),
            size: NSSize(width: 348, height: 240)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the receiver details"
            )
            func text(_ words: String) throws -> AccessibilityTree.Node {
                try #require(
                    tree.nodes.first { $0.textWords == words },
                    "The details show no \(words): \(tree.nodes)"
                )
            }
            let name = try text("Model")
            let value = try text(model)
            // A value that fits on one line.
            let type = try text("Chromecast")
            #expect(name.x >= 0)
            #expect(value.x >= name.x + name.width)
            #expect(value.x + value.width <= window.frame.width)
            // The value has the room the name leaves, not half the row.
            #expect(value.width > window.frame.width / 2)
            // Inside the width, only a value on more than one line shows
            // all 80 characters.
            #expect(value.height > type.height)
        }
    }
}
