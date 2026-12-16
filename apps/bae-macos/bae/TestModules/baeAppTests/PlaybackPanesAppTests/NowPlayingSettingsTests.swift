import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Now playing volume, repeat and output", .serialized)
struct NowPlayingSettingsTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("Dragging Volume sends live levels and stores the drop level once")
    func volumeDragShowsAndStoresTheDropLevel() async throws {
        try await Fixture.open { playback, run in
            let control = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: VolumeSliderInput.Control.self)
            )
            _ = try run.playbackAccessibilityNode("Volume", role: .slider)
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
            let calls = try #require(run.fake?.line.calls)
            let mark = calls.all.count
            try await run.checkPlaybackInteraction(.changePlaybackVolume) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: false,
                    volume: 0.5,
                    muted: false
                )
            } perform: {
                try HostedInput.track(control, at: start, releasedAt: end)
                try await Wait.until("the final volume write") {
                    calls.all.dropFirst(mark)
                        .contains { $0.name == "setVolume" }
                }
            } shows: { () async throws in
                let recent = calls.all.dropFirst(mark)
                let live = recent.filter { $0.name == "setVolumeLive" }
                    .compactMap { Float($0.arguments) }
                #expect(live.count == 2)
                #expect(live.first.map { abs($0 - 0.25) < 0.01 } == true)
                #expect(live.last.map { abs($0 - 0.5) < 0.01 } == true)
                let writes = recent.filter { $0.name == "setVolume" }
                #expect(writes.count == 1)
                let write = try #require(writes.first)
                let level = try #require(Float(write.arguments))
                #expect(abs(level - 0.5) < 0.01)
                let visible = try run.playbackAccessibilityNode(
                    "Volume",
                    role: .slider
                )
                guard case .number(let percent) = visible.value else {
                    Issue.record("Volume has no displayed percentage")
                    return
                }
                #expect(percent == 50)
            }
        }
    }

    @Test("Mute switches the volume control to Unmute")
    func muteShowsUnmute() async throws {
        try await changeMute(from: false, interaction: .mutePlayback)
    }

    @Test("Unmute switches the volume control to Mute")
    func unmuteShowsMute() async throws {
        try await changeMute(from: true, interaction: .unmutePlayback)
    }

    private func changeMute(from muted: Bool, interaction: Interaction)
        async throws
    {
        try await Fixture.open(muted: muted) { playback, run in
            let point = try run.middle(of: muted ? "Unmute" : "Mute")
            try await run.checkPlaybackInteraction(
                interaction,
                calls: [RecordedCall("setMuted", "\(!muted)")]
            ) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: false,
                    volume: 0.25,
                    muted: !muted
                )
            } perform: {
                try run.click(at: point)
            } shows: { () async throws in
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
            interaction: .repeatContext
        )
    }

    @Test("Repeat steps from All to One")
    func repeatAllShowsOne() async throws {
        try await repeatMode(
            from: .context,
            to: .track,
            reading: "One",
            interaction: .repeatTrack
        )
    }

    @Test("Repeat steps from One to Off")
    func repeatOneShowsOff() async throws {
        try await repeatMode(
            from: .track,
            to: .off,
            reading: "Off",
            interaction: .repeatOff
        )
    }

    private func repeatMode(
        from mode: BridgeRepeatMode,
        to selected: BridgeRepeatMode,
        reading: String,
        interaction: Interaction
    ) async throws {
        try await Fixture.open(repeatMode: mode) { playback, run in
            let point = try run.middle(of: "Repeat")
            try await run.checkPlaybackInteraction(
                interaction,
                calls: [RecordedCall("setRepeatMode", "\(selected)")]
            ) {
                playback.queueStatus.owe(Fixture.status(repeatMode: selected))
            } perform: {
                try run.click(at: point)
            } shows: { () async throws in
                let repeatButton = try run.playbackAccessibilityNode(
                    "Repeat",
                    role: .button
                )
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
        try await Fixture.open(castEnabled: true) { _, run in
            let button = try run.accessibleButton("Play on…")
            run.window.layoutIfNeeded()
            try await run.checkPlaybackInteraction(
                .openPlayOn,
                calls: [RecordedCall("startCastDiscovery", "picker")],
                perform: {
                    #expect(
                        AXUIElementPerformAction(
                            button,
                            kAXPressAction as CFString
                        )
                            == .success
                    )
                },
                shows: { () async throws in
                    let empty = try await run.layerElement("No receivers found")
                    #expect(
                        try run.layerWords(in: empty.window).contains("Play on")
                    )
                }
            )
        }
    }
}
