import BaeKit
import FakeCore
import Foundation
import Testing

extension FakeHistory {
    /// This device's person, whose plays the first two are.
    static let runPerson = BridgeMemberRef(
        member: "member-self",
        name: "Test Person",
        initials: "TP",
        avatarVersion: nil
    )
    /// The other person of the library, whose play is the third.
    static let runGuest = BridgeMemberRef(
        member: "member-guest",
        name: "Guest Person",
        initials: "GP",
        avatarVersion: nil
    )

    /// The three plays of the run library, newest first: tracks 1 and 2 of
    /// Album 10 by this device's person on one day, and track 3 of Album 11 by
    /// the guest on the day before.
    static func runLibrary() throws -> FakeHistory {
        try FakeHistory(
            plays: [
                play(album: 10, track: 1, by: runPerson, at: 1_790_000_000),
                play(album: 10, track: 2, by: runPerson, at: 1_789_999_000),
                play(album: 11, track: 3, by: runGuest, at: 1_789_900_000),
            ],
            people: [runPerson, runGuest]
        )
    }

    /// The titles of the run library's plays, newest first.
    static let runTitles = [
        "Album 10 Track 1", "Album 10 Track 2", "Album 11 Track 3",
    ]

    private static func play(
        album: Int,
        track: Int,
        by member: BridgeMemberRef,
        at seconds: Int64
    ) throws -> BridgeHistoryPlay {
        let date = Date(timeIntervalSince1970: TimeInterval(seconds))
        let parts = Calendar.current.dateComponents(
            [.year, .month, .day],
            from: date
        )
        let year = try #require(
            parts.year,
            "The calendar must return a year for \(date)."
        )
        let month = try #require(
            parts.month,
            "The calendar must return a month for \(date)."
        )
        let day = try #require(
            parts.day,
            "The calendar must return a day for \(date)."
        )
        return BridgeHistoryPlay(
            id: "play-\(album)-\(track)",
            track: BridgeListedTrack(
                trackId: "track-\(album)-\(track)",
                display: BridgeTrackDisplay(
                    title: "Album \(album) Track \(track)",
                    artistLine: .named("Artist"),
                    albumId: "album-\(album)",
                    releaseId: "release-\(album)",
                    albumTitle: "Album \(album)",
                    coverImage: nil
                ),
                durationClock: .length(ms: 180_000),
                durationMs: 180_000,
                rating: .hidden
            ),
            startedAt: seconds * 1000,
            playedOn: BridgeDay(
                year: Int32(year),
                month: UInt8(month),
                day: UInt8(day)
            ),
            opensDay: track != 2,
            member: member
        )
    }
}
