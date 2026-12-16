import BaeKit
import FakeCore

/// The plays and people the History tests give the fake core: Ana's device,
/// and Ben, who has played on it, and Cleo, who has not.
enum HistoryFixture {
    static let ana = FakeHistory.person("Ana")
    static let ben = FakeHistory.person("Ben")
    static let cleo = FakeHistory.person("Cleo")

    static let newerDay = BridgeDay(year: 2026, month: 3, day: 14)
    static let olderDay = BridgeDay(year: 2026, month: 3, day: 12)

    static let people = [ana, ben, cleo]

    /// Three plays of the twelve-disc album's tracks, newest first: Ana's
    /// and Ben's on one day and Ana's on an earlier one.
    static let plays = [
        FakeHistory.play(
            "Track 1-01",
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-1-1",
            by: ana,
            on: newerDay,
            at: 18,
            30
        ),
        FakeHistory.play(
            "Track 2-03",
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-2-3",
            by: ben,
            on: newerDay,
            at: 17,
            10
        ),
        FakeHistory.play(
            "Track 3-02",
            of: .twelveDiscs,
            trackId: "\(FakeAlbumPage.twelveDiscsId)-3-2",
            by: ana,
            on: olderDay,
            at: 9,
            5
        ),
    ]

    static let withPlays = FakeHistory(plays: plays, people: people)
    static let withoutPlays = FakeHistory(plays: [], people: people)
}
