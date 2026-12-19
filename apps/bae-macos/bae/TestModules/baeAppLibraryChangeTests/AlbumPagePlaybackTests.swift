import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person plays and queues from an open album's page, in a window of the
/// running app: with Play, the album's menu, and a track's row and menu. Each
/// test checks what the page, the now-playing bar or the queue then shows,
/// and each view's work against its budget.
///
/// Spec, §2.4, *The album page*; §7.1, the queue: a play of a release clears
/// Up next, and Play next and Add to queue put tracks at its front or end;
/// §9.7, the track menu and a double click on a row.
@MainActor
@Suite("Playing from an album's page", .serialized)
struct AlbumPagePlaybackTests {
    private static let album = PageAlbum.played

    @Test("Play plays the album from its first track")
    func playPlaysTheAlbum() async throws {
        try await PlaybackWindow.open { run in
            try await run.openPage(of: Self.album)
            let play = try run.pageControl("Play")
            let over = try await run.overBudget(.playAlbum) {
                try run.click(centerOf: play)
            }
            let first = run.tracks(of: Self.album)[0]
            #expect(try run.isPlaying(first))
            #expect(try run.pageMarksPlaying(first))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Shuffle in the album's menu plays the album with shuffle on")
    func shufflePlaysTheAlbumShuffled() async throws {
        try await PlaybackWindow.open { run in
            try await run.openPage(of: Self.album)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.shuffleAlbum) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Shuffle")
                }
                let tracks = run.tracks(of: Self.album)
                #expect(try tracks.contains { try run.isPlaying($0) })
                #expect(
                    try run.element(named: "Turn off shuffle", as: .button)
                        != nil
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Play next in the album's menu puts its tracks first in Up next")
    func playNextPutsTheAlbumFirst() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                // A track already queued, which the album goes before.
                try await run.queueFromRow(tracks[3])
                let options = try run.pageControl("Album options")
                let over = try await run.overBudget(.playAlbumNext) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Play next")
                }
                #expect(try run.upNext() == tracks + [tracks[3]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Add to queue in the album's menu puts its tracks last in Up next")
    func addToQueuePutsTheAlbumLast() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                try await run.queueFromRow(tracks[3])
                let options = try run.pageControl("Album options")
                let over = try await run.overBudget(.addAlbumToQueue) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Add to queue")
                }
                #expect(try run.upNext() == [tracks[3]] + tracks)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A double click on a track's row plays the album from that track")
    func doubleClickPlaysFromTheTrack() async throws {
        try await PlaybackWindow.open { run in
            try await run.openPage(of: Self.album)
            let track = run.tracks(of: Self.album)[2]
            let row = try await run.pageText(track)
            let over = try await run.overBudget(.playFromTrack) {
                try run.doubleClick(at: row.center)
            }
            #expect(try run.isPlaying(track))
            #expect(try run.pageMarksPlaying(track))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Play in a track's menu plays the album from that track")
    func playInTheMenuPlaysFromTheTrack() async throws {
        try await PlaybackWindow.open { run in
            try await run.openPage(of: Self.album)
            let track = run.tracks(of: Self.album)[1]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                let over = try await run.overBudget(.playTrackFromMenu) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Play")
                }
                #expect(try run.isPlaying(track))
                #expect(try run.pageMarksPlaying(track))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Play next in a track's menu puts the track first in Up next")
    func playNextInTheMenuPutsTheTrackFirst() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                try await run.queueFromRow(tracks[3])
                let row = try await run.pageText(tracks[1])
                let over = try await run.overBudget(.playTrackNext) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Play next")
                }
                #expect(try run.upNext() == [tracks[1], tracks[3]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Add to queue in a track's menu puts the track last in Up next")
    func addToQueueInTheMenuPutsTheTrackLast() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                try await run.queueFromRow(tracks[3])
                let row = try await run.pageText(tracks[1])
                let over = try await run.overBudget(.addTrackToQueue) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to queue")
                }
                #expect(try run.upNext() == [tracks[3], tracks[1]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Play in the menu of picked tracks plays them in the album's order")
    func playPickedPlaysThem() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.pick([tracks[2], tracks[1]])
            let row = try await run.pageText(tracks[2])
            try await run.withKeyFocus {
                let over = try await run.overBudget(.playPickedTracks) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Play 2 tracks")
                }
                #expect(try run.isPlaying(tracks[1]))
                #expect(try run.lists("These tracks"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Play next in the menu of picked tracks puts them first in Up next")
    func playPickedNextPutsThemFirst() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                try await run.queueFromRow(tracks[3])
                try await run.pick([tracks[2], tracks[1]])
                let row = try await run.pageText(tracks[2])
                let over = try await run.overBudget(.playPickedNext) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Play next")
                }
                #expect(try run.upNext() == [tracks[1], tracks[2], tracks[3]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Add to queue in the menu of picked tracks puts them last in Up next")
    func addPickedToQueuePutsThemLast() async throws {
        try await PlaybackWindow.open { run in
            try await run.openQueue()
            try await run.openPage(of: Self.album)
            let tracks = run.tracks(of: Self.album)
            try await run.withKeyFocus {
                try await run.queueFromRow(tracks[3])
                try await run.pick([tracks[2], tracks[1]])
                let row = try await run.pageText(tracks[2])
                let over = try await run.overBudget(.addPickedToQueue) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to queue")
                }
                #expect(try run.upNext() == [tracks[3], tracks[1], tracks[2]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension GridWindow {
    /// Queues the open page's track `title` from its menu, as the test's
    /// setup.
    fileprivate func queueFromRow(_ title: String) async throws {
        let row = try await pageText(title)
        try rightClick(at: row.center)
        try await chooseInMenu("Add to queue")
        try await settled("Up next to list \(title)") {
            try upNext() == [title]
        }
    }
}
