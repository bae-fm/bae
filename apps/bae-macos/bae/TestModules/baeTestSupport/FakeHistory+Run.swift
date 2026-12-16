import BaeKit
import FakeCore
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

    /// The run library's three plays, newest first, under two local dates.
    static func runLibrary(albums: [FakeAlbumPage]) throws -> FakeHistory {
        let first = try #require(albums.first { $0.album.id == "album-10" })
        let second = try #require(albums.first { $0.album.id == "album-11" })
        let today = BridgeDay(year: 2026, month: 9, day: 21)
        let yesterday = BridgeDay(year: 2026, month: 9, day: 20)
        return FakeHistory(
            plays: [
                play(
                    of: first,
                    trackId: "track-10-1",
                    by: runPerson,
                    on: today,
                    at: (14, 13)
                ),
                play(
                    of: first,
                    trackId: "track-10-2",
                    by: runPerson,
                    on: today,
                    at: (13, 56)
                ),
                play(
                    of: second,
                    trackId: "track-11-3",
                    by: runGuest,
                    on: yesterday,
                    at: (10, 26)
                ),
            ],
            people: [runPerson, runGuest]
        )
    }

    /// The titles of the run library's plays, newest first.
    static let runTitles = [
        "Album 10 Track 1", "Album 10 Track 2", "Album 11 Track 3",
    ]
}
