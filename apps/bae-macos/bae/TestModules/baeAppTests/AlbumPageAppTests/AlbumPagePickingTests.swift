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

/// The person picks tracks of an open album's page, in a window of the running
/// app. Each test checks which rows then read as selected, and each view's
/// work against its budget.
///
/// Spec, §2.1: cmd-click picks or unpicks a row, shift-click picks the rows
/// from the last pick to the one clicked, and a plain click clears the picks;
/// screen readers identify each picked track as selected.
@MainActor
@Suite("Picking tracks on an album's page")
struct AlbumPagePickingTests {
    private static let tracks = (1...4).map { "Album 30 Track \($0)" }

    @Test("A Command-click on a row picks its track")
    func commandClickPicksTheTrack() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let row = try await run.pageText(Self.tracks[1])
            let over = try await run.overBudget(.pickTrack) {
                try run.queuedClick(at: row.center, modifiers: .command)
            }
            #expect(try run.pickedTracks(of: Self.tracks) == [Self.tracks[1]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A Shift-click picks the tracks from the last pick to the row")
    func shiftClickPicksTheRange() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let first = try await run.pageText(Self.tracks[0])
            try run.queuedClick(at: first.center, modifiers: .command)
            try await run.settled("the first row to be picked") {
                try run.pickedTracks(of: Self.tracks) == [Self.tracks[0]]
            }
            let third = try await run.pageText(Self.tracks[2])
            let over = try await run.overBudget(.pickTrackRange) {
                try run.queuedClick(at: third.center, modifiers: .shift)
            }
            #expect(
                try run.pickedTracks(of: Self.tracks)
                    == Array(Self.tracks[0...2])
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A plain click on a row clears the picks")
    func plainClickClearsThePicks() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let first = try await run.pageText(Self.tracks[0])
            try run.queuedClick(at: first.center, modifiers: .command)
            try await run.settled("the first row to be picked") {
                try run.pickedTracks(of: Self.tracks) == [Self.tracks[0]]
            }
            let second = try await run.pageText(Self.tracks[1])
            let over = try await run.overBudget(.clearPickedTracks) {
                try run.queuedClick(at: second.center, modifiers: [])
            }
            #expect(try run.pickedTracks(of: Self.tracks) == [])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension GridWindow {
    /// Which of `tracks` the open page's rows read as selected, in order.
    fileprivate func pickedTracks(of tracks: [String]) throws -> [String] {
        let nodes = try pageNodes()
        return tracks.filter { track in
            nodes.contains { $0.textWords == track && $0.selected == true }
        }
    }
}
