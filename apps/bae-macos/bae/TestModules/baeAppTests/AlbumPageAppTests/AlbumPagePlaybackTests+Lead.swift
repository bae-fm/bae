import AppKit
import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension AlbumPagePlaybackTests {
    @Test("The button in the playing row's lead pauses it and resumes it")
    func theLeadPausesAndResumesThePlayingTrack() async throws {
        let track = WindowAlbum.listedTracks[1]
        let now = BridgeNowPlayingTrack.fake(track)
        let title = track.display.title
        let clock = ManualClock()
        func seed(_ playback: FakePlayback) {
            playback.queueStatus.owe(
                .fake(hasContext: true, sourceTitle: PageAlbum.title)
            )
            playback.upNext.owe([])
        }
        try await WindowAlbum.open(prepare: seed, debounceClock: clock) {
            run,
            app in
            let playback = app.handle.fakePlayback
            try await run.openPage(of: PageAlbum.title)
            playback.owePlaybackValues(
                .fake(.playing(track: now), volume: 0.25)
            )
            playback.timeline.owe(
                FakePlaybackState.timeline(of: now, positionMs: 0)
            )
            try await run.settled("the row of \(title) to mark it playing") {
                try run.pageMarksPlaying(title)
            }
            let row = try run.trackRow(
                titledAt: try await run.pageText(title)
            )
            try HostedInput.hover(at: row.point, in: row.view, of: run.window)
            await clock.untilSleeps(begun: 1)
            clock.advance(by: .milliseconds(50))
            try await run.settled("the row's Pause") {
                try run.button(named: "Pause", in: row) != nil
            }
            let pause = try #require(try run.button(named: "Pause", in: row))
            var over = try await run.overBudget(.pauseFromTrackLead) {
                try run.click(at: pause.center)
                try await run.settled("core to receive the pause") {
                    app.handle.line.calls.all.contains { $0.name == "pause" }
                }
            }
            playback.owePlaybackValues(.fakePaused(now, volume: 0.25))
            // The hovered lead's button reads Play in place of the paused mark.
            try await run.settled("the row of \(title) to offer Play") {
                try run.button(named: "Play", in: row) != nil
            }
            let resume = try #require(try run.button(named: "Play", in: row))
            over += try await run.overBudget(.resumeFromTrackLead) {
                try run.click(at: resume.center)
                try await run.settled("core to receive the resume") {
                    app.handle.line.calls.all.contains { $0.name == "resume" }
                }
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The pointer swaps the playing row's glyph and not the row's size")
    func pointerSwapsTheCurrentRowsGlyph() async throws {
        let track = WindowAlbum.listedTracks[1]
        let now = BridgeNowPlayingTrack.fake(track)
        let title = track.display.title
        let clock = ManualClock()
        func seed(_ playback: FakePlayback) {
            playback.queueStatus.owe(
                .fake(hasContext: true, sourceTitle: PageAlbum.title)
            )
            playback.upNext.owe([])
        }
        try await WindowAlbum.open(prepare: seed, debounceClock: clock) {
            run,
            app in
            let playback = app.handle.fakePlayback
            try await run.openPage(of: PageAlbum.title)
            playback.owePlaybackValues(
                .fake(.playing(track: now), volume: 0.25)
            )
            playback.timeline.owe(
                FakePlaybackState.timeline(of: now, positionMs: 0)
            )
            try await run.settled("the row of \(title) to mark it playing") {
                try run.pageMarksPlaying(title)
            }
            let titleFrame = try await run.pageText(title)
            let row = try run.trackRow(titledAt: titleFrame)
            let size = row.view.frame.size

            var over = try await run.overBudget(.restOnTrackRow) {
                let begun = clock.sleepsBegun
                try HostedInput.hover(
                    at: row.point,
                    in: row.view,
                    of: run.window
                )
                await clock.untilSleeps(begun: begun + 1)
                clock.advance(by: .milliseconds(50))
                try await run.settled("the row's Pause") {
                    try run.button(named: "Pause", in: row) != nil
                }
            }
            #expect(row.view.frame.size == size)
            #expect(try await run.pageText(title) == titleFrame)

            let pause = try #require(try run.button(named: "Pause", in: row))
            over += try await run.overBudget(.pauseFromTrackLead) {
                try run.click(at: pause.center)
                try await run.settled("core to receive the pause") {
                    app.handle.line.calls.all.contains { $0.name == "pause" }
                }
            }

            over += try await run.overBudget(.leaveTrackRow) {
                try HostedInput.leave(row.view, of: run.window)
                try await run.settled("the row to hide its Pause") {
                    try run.button(named: "Pause", in: row) == nil
                }
            }
            #expect(try run.pageMarksPlaying(title))
            #expect(row.view.frame.size == size)
            #expect(try await run.pageText(title) == titleFrame)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
