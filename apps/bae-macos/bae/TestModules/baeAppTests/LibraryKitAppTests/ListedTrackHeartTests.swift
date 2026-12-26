import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The heart in the menu of a playlist's track, over a fake core.
///
/// Spec, §5.3: under *Heart*, a track's menu offers *Add heart* or *Remove
/// heart*.
@MainActor
@Suite("A listed track's heart", .serialized)
struct ListedTrackHeartTests {
    @Test("A refused heart shows why, and the row shows its stored heart again")
    func failedHeartWriteReturnsTheRowToItsStoredHeart() async throws {
        var track = FakePlaylistState.harborLights
        track.rating = .heart(hearted: false)
        let title = track.display.title
        let failure = BridgeError.Diagnostic(
            category: .internal,
            detail: "Test write failure"
        )
        let line = try #require(DisplayError(failure)).line
        let id = FakePlaylistState.nightDriveId
        let playlists = FakePlaylistState(
            playlists: [
                .init(
                    id: id,
                    name: "Night Drive",
                    yours: true,
                    entries: [
                        .init(positionId: "\(id)-entry", track: track)
                    ]
                )
            ],
            tracks: [track]
        )
        try await PlaybackInteractionWindow.openPlaylistPage(of: playlists) {
            run,
            owed in
            run.app.handle.fakeSettings.heartSaveFailure = failure
            // The save waits, so that the menu is read while it runs.
            owed.hold(call: "setHearted")
            try await run.withKeyFocus {
                var over = try await run.overBudget(.heartListedTrack) {
                    try run.rightClick(at: try run.textFrame(title).center)
                    try await run.chooseInMenu("Add heart")
                }
                #expect(
                    try Self.heartLine(of: title, in: run) == "Remove heart"
                )
                over += try await run.overBudget(
                    .refuseListedTrackHeart,
                    settling: "the alert to show",
                    until: { run.questionPanel != nil }
                ) {
                    #expect(owed.handOnHeld(call: "setHearted"))
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try await run.closeAlert(saying: line)
                #expect(
                    try Self.heartLine(of: title, in: run) == "Add heart"
                )
            }
            #expect(try !run.windowWords().contains("Hearted"))
            #expect(
                run.calls("setHearted") == [
                    "\(BridgeRatingTarget.track(id: track.trackId)), true"
                ]
            )
        }
    }

    /// The heart command that the menu of the row titled `title` lists.
    private static func heartLine(
        of title: String,
        in run: HarnessWindow
    ) throws -> String {
        try run.rightClick(at: try run.textFrame(title).center)
        let listed = OpenMenu.titles()
        try HostedMenus.close()
        return try #require(
            listed.first { $0.hasSuffix("heart") },
            "the menu lists \(listed)"
        )
    }
}
