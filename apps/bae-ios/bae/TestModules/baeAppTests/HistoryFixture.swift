import BaeKit
import FakeCore

/// The plays and people the History tests give the fake core: Ana's device,
/// and Ben, who has played on it, and Cleo, who has not.
enum HistoryFixture {
    static let ana = FakeHistory.person("Ana")
    static let ben = FakeHistory.person("Ben")
    static let cleo = FakeHistory.person("Cleo")

    static let newerDay = BridgeDay(year: 2026, month: 3, day: 14)
    static let olderDay = BridgeDay(year: 2026, month: 3, day: 13)

    static let people = [ana, ben, cleo]

    /// Three plays of the twelve-disc album's tracks, newest first: Ana's
    /// and Ben's on one day and Ana's on the day before.
    static let plays = [
        FakeHistory.play(
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-1-1",
            by: ana,
            on: newerDay,
            at: (18, 30)
        ),
        FakeHistory.play(
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-2-3",
            by: ben,
            on: newerDay,
            at: (17, 10)
        ),
        FakeHistory.play(
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-3-2",
            by: ana,
            on: olderDay,
            at: (9, 5)
        ),
    ]

    /// Ana's plays of the first three discs' tracks on one day, newest first,
    /// which fill more than the screen.
    static let manyPlays = FakeAlbumPage.twelveDiscTrackCounts.prefix(3).enumerated()
        .flatMap { disc, count in
            (1...count).map { play(of: "\(disc + 1)-\($0)", at: (17, 0)) }
        }

    /// A play that starts after `manyPlays`.
    static let laterPlay = play(of: "4-1", at: (19, 0))

    private static func play(of track: String, at time: (hour: Int, minute: Int))
        -> BridgeHistoryPlay
    {
        FakeHistory.play(
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-\(track)",
            by: ana,
            on: newerDay,
            at: time
        )
    }

    static let withPlays = FakeHistory(plays: plays, people: people)
    static let withoutPlays = FakeHistory(plays: [], people: people)
}
