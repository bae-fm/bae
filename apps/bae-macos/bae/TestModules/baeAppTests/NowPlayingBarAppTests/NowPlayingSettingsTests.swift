import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Now playing volume, repeat and output", .serialized)
struct NowPlayingSettingsTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("Dragging Volume sends live levels and stores the drop level once")
    func volumeDragShowsAndStoresTheDropLevel() async throws {
        try await Fixture.open { playback, run, line in
            try await run.withKeyFocus {
                let control = try #require(
                    run.window.contentView?
                        .firstDescendant(ofType: VolumeSliderInput.Control.self)
                )
                _ = try run.control("Volume", as: .slider)
                run.window.layoutIfNeeded()
                let frame = control.bounds
                let start = control.convert(
                    CGPoint(x: frame.width / 4, y: frame.midY),
                    to: nil
                )
                let end = control.convert(
                    CGPoint(x: frame.midX, y: frame.midY),
                    to: nil
                )
                let calls = line.calls
                let mark = calls.all.count
                line.hold(call: "setVolume")
                try await run.checkPlaybackInteraction(
                    .playback(.changePlaybackVolume),
                    on: line
                ) {
                    #expect(control.accessibilityValue() as? Int == 50)
                    playback.oweNowPlaying(
                        Fixture.current,
                        playing: false,
                        volume: 0.5,
                        muted: false
                    )
                    try await run.settled()
                    try #require(line.handOnHeld(call: "setVolume"))
                } perform: {
                    try HostedInput.track(
                        in: run.window,
                        at: start,
                        draggedTo: end,
                        releasedAt: end
                    )
                    try await Wait.until("the final volume write") {
                        calls.all.dropFirst(mark)
                            .contains { $0.name == "setVolume" }
                    }
                } shows: { () throws in
                    try expectVolumeCalls(calls.all.dropFirst(mark))
                    let visible = try run.control("Volume", as: .slider)
                    guard case .number(let percent) = visible.value else {
                        Issue.record("Volume has no displayed percentage")
                        return
                    }
                    #expect(percent == 50)
                }
            }
        }
    }

    private func expectVolumeCalls(_ recent: ArraySlice<RecordedCall>) throws {
        let live = recent.filter { $0.name == "setVolumeLive" }
        let levels = try live.map { call in
            try #require(Float(call.arguments), "Volume sent \(call.arguments)")
        }
        #expect(levels.count == 2)
        #expect(levels.first.map { abs($0 - 0.25) < 0.01 } == true)
        #expect(levels.last.map { abs($0 - 0.5) < 0.01 } == true)
        let writes = recent.filter { $0.name == "setVolume" }
        #expect(writes.count == 1)
        let write = try #require(writes.first)
        let level = try #require(Float(write.arguments))
        #expect(abs(level - 0.5) < 0.01)
    }

    @Test("Mute switches the volume control to Unmute")
    func muteShowsUnmute() async throws {
        try await changeMute(from: false, interaction: .playback(.mutePlayback))
    }

    @Test("Unmute switches the volume control to Mute")
    func unmuteShowsMute() async throws {
        try await changeMute(
            from: true,
            interaction: .playback(.unmutePlayback)
        )
    }

    private func changeMute(from muted: Bool, interaction: Interaction)
        async throws
    {
        try await Fixture.open(muted: muted) { playback, run, line in
            let point = try run.middle(of: muted ? "Unmute" : "Mute")
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: RecordedCall("setMuted", "\(!muted)")
            ) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: false,
                    volume: 0.25,
                    muted: !muted
                )
            } perform: {
                try run.click(at: point)
            } shows: { () throws in
                #expect(
                    try run.element(
                        named: muted ? "Mute" : "Unmute",
                        as: .button
                    ) != nil
                )
            }
        }
    }

    @Test("Repeat steps from Off to All")
    func repeatOffShowsAll() async throws {
        try await repeatMode(
            from: .off,
            to: .context,
            reading: "All",
            interaction: .playback(.repeatContext)
        )
    }

    @Test("Repeat steps from All to One")
    func repeatAllShowsOne() async throws {
        try await repeatMode(
            from: .context,
            to: .track,
            reading: "One",
            interaction: .playback(.repeatTrack)
        )
    }

    @Test("Repeat steps from One to Off")
    func repeatOneShowsOff() async throws {
        try await repeatMode(
            from: .track,
            to: .off,
            reading: "Off",
            interaction: .playback(.repeatOff)
        )
    }

    private func repeatMode(
        from mode: BridgeRepeatMode,
        to selected: BridgeRepeatMode,
        reading: String,
        interaction: Interaction
    ) async throws {
        try await Fixture.open(repeatMode: mode) { playback, run, line in
            let point = try run.middle(of: "Repeat")
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: RecordedCall("setRepeatMode", "\(selected)")
            ) {
                playback.queueStatus.owe(Fixture.status(repeatMode: selected))
            } perform: {
                try run.click(at: point)
            } shows: { () throws in
                let repeatButton = try run.control("Repeat")
                guard case .text(let value) = repeatButton.value else {
                    Issue.record("Repeat has no displayed mode")
                    return
                }
                #expect(value == reading)
            }
        }
    }

    @Test("Play on opens the picker with its no-receivers message")
    func playOnShowsTheEmptyPicker() async throws {
        try await Fixture.open(castEnabled: true) { _, run, line in
            // The picker takes the Mac's key focus.
            try await run.withKeyFocus {
                let point = try run.middle(of: "Play on…")
                try await run.checkPlaybackInteraction(
                    .playback(.openPlayOn),
                    on: line,
                    call: RecordedCall("startCastDiscovery", "picker"),
                    perform: {
                        try await run.pressAndRelease(at: point)
                    },
                    shows: {
                        let empty = try await run.layerElement(
                            "No receivers found"
                        )
                        #expect(
                            try run.layerWords(in: empty.window)
                                .contains("Play on")
                        )
                    }
                )
            }
        }
    }

    @Test("The open picker shows a receiver that core finds")
    func openPickerShowsAFoundReceiver() async throws {
        try await Fixture.open(castEnabled: true) { playback, run, _ in
            // The picker takes the Mac's key focus.
            try await run.withKeyFocus {
                try await run.pressAndRelease(
                    at: try run.middle(of: "Play on…")
                )
                _ = try await run.layerElement("No receivers found")

                playback.findCastReceivers([
                    BridgeListedCastReceiver(
                        receiver: BridgeCastReceiver(
                            id: "receiver",
                            name: "Test Room",
                            kind: .cast,
                            model: "Test Model",
                            address: "192.0.2.27",
                            takesVolume: true
                        ),
                        isCasting: false
                    )
                ])

                _ = try await run.layerElement("Test Room, Chromecast")
            }
        }
    }
}

extension NowPlayingSettingsTests {
    /// The receiver's line takes the slider's place during the drag, so
    /// neither the rest of the drag nor its release reaches the slider.
    @Test("A receiver that takes no volume ends a drag of the volume")
    func aDragEndsWhenAReceiverTakesTheVolume() async throws {
        let size = NSSize(width: 240, height: 60)
        let shown = ShownVolume()
        var moved: [Float] = []
        var cancels = 0
        var stored: [Float] = []
        var takeTheVolume: () -> Void = {}
        try await HostedComponent.hosting(
            ShownVolumeSlider(
                shown: shown,
                onDrag: {
                    moved.append($0)
                    takeTheVolume()
                },
                onDragCancelled: { cancels += 1 },
                onChange: { stored.append($0) }
            )
            .frame(width: size.width, height: size.height),
            size: size
        ) { component in
            let host = component.host
            try await component.settle()
            let control = try #require(
                host.firstDescendant(ofType: VolumeSliderInput.Control.self)
            )
            let start = control.convert(
                CGPoint(x: control.bounds.width / 4, y: control.bounds.midY),
                to: nil
            )
            let end = control.convert(
                CGPoint(x: control.bounds.midX, y: control.bounds.midY),
                to: nil
            )
            takeTheVolume = {
                shown.controls = .setOnReceiver("Living Room")
                host.layoutSubtreeIfNeeded()
            }
            try await component.interact(
                .playback(.dragVolumeAsAReceiverTakesIt)
            ) {
                try HostedInput.track(
                    in: component.window,
                    at: start,
                    draggedTo: end,
                    releasedAt: end
                )
            }
            #expect(control.window == nil, "the line took the slider's place")

            shown.controls = ShownVolume.stored
            try await component.settle()
            let slider = try #require(
                host.firstDescendant(ofType: VolumeSliderInput.Control.self)
            )
            #expect(slider.accessibilityValue() as? Int == 80)
            #expect(moved.count == 1, "moved to \(moved)")
            #expect(cancels == 1)
            #expect(stored == [])
        }
    }
}

/// What the volume's slider shows, which a test changes as core would.
@MainActor
@Observable
private final class ShownVolume {
    static let stored = MacVolumeSlider.Controls.controls(
        PlaybackSettings(volume: 0.8, isMuted: false, repeatMode: .off)
    )
    var controls = stored
}

private struct ShownVolumeSlider: View {
    let shown: ShownVolume
    let onDrag: (Float) -> Void
    let onDragCancelled: () -> Void
    let onChange: (Float) async -> Void

    var body: some View {
        MacVolumeSlider(
            controls: shown.controls,
            onDrag: onDrag,
            onDragCancelled: onDragCancelled,
            onChange: onChange,
            onSetMuted: { _ in }
        )
    }
}
