import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import Testing

/// A list of plays whose view answers only once the test opens it, and
/// what each History read asked for.
private final class HistoryReads: @unchecked Sendable {
    private let lock = NSLock()
    private var asked: [String?] = []
    private let personRead = AsyncStream<Void>.makeStream()
    private let held = AsyncStream<Void>.makeStream()

    var people: [String?] { lock.withLock { asked } }

    /// A library whose History answers everyone's plays with `everyone` at
    /// once, and a person's with `theirs` once `release` runs.
    func library(
        everyone: [BridgeHistoryPlay],
        theirs: [BridgeHistoryPlay]
    ) -> Library {
        Library(historyList: { [self] person in
            lock.withLock { asked.append(person) }
            guard person != nil else {
                return .fixed(everyone, answers: UnansweredCount())
            }
            personRead.continuation.yield()
            return heldList(theirs)
        })
    }

    func waitForPersonRead() async {
        var reads = personRead.stream.makeAsyncIterator()
        _ = await reads.next()
    }

    /// Let the held list answer its first rows.
    func release() {
        held.continuation.yield()
    }

    private func heldList(
        _ rows: [BridgeHistoryPlay]
    ) -> BridgeListQueries<BridgeHistoryPlay> {
        let stream = held.stream
        let fixed = BridgeListQueries<BridgeHistoryPlay>
            .fixed(rows, answers: UnansweredCount())
        return BridgeListQueries(
            view: { first, last in
                ListViewQuery(
                    setVisible: { _, _ in },
                    values: PulledValues(read: {
                        for await _ in stream {
                            return ListViewAnswer(
                                window: BridgeListQueries.fixedDelivery(
                                    first: Int(first),
                                    last: Int(last),
                                    rows: rows,
                                    sections: nil
                                )
                            )
                        }
                        throw CancellationError()
                    })
                )
            },
            count: fixed.count
        )
    }
}

private func play(_ title: String, by person: String) -> BridgeHistoryPlay {
    BridgeHistoryPlay(
        id: "play-\(title)",
        track: BridgeListedTrack(
            trackId: "track-\(title)",
            display: BridgeTrackDisplay(
                title: title,
                artistLine: .named("Artist Name"),
                albumId: "album-1",
                releaseId: "release-1",
                albumTitle: "Album Title",
                coverImage: nil
            ),
            durationClock: BridgeDurationClock.length(ms: 180_000),
            durationMs: 180_000,
            rating: .hidden
        ),
        startedAt: 0,
        playedOn: BridgeDay(year: 2026, month: 10, day: 18),
        opensDay: true,
        member: BridgeMemberRef(
            member: person,
            name: person,
            initials: String(person.prefix(1)),
            avatarVersion: nil
        )
    )
}

@Suite("HistoryStore")
struct HistoryStoreTests {
    @MainActor
    @Test(
        "a new choice of whose plays opens a new read, and the last plays stay until it answers"
    )
    func theLastPlaysStayUntilTheNewReadAnswers() async {
        let reads = HistoryReads()
        let store = HistoryStore(
            library: reads.library(
                everyone: [play("One", by: "ana"), play("Two", by: "ben")],
                theirs: [play("Two", by: "ben")]
            ),
            onError: { Issue.record("Read failed: \($0)") }
        )

        await store.show(person: nil)
        #expect(store.count?.rows == 2)
        let everyone = store.shown?.epoch

        let opening = Task { await store.show(person: "ben") }
        await reads.waitForPersonRead()
        #expect(reads.people == [nil, "ben"])
        #expect(store.shown?.epoch == everyone)

        reads.release()
        await opening.value
        #expect(store.shown?.epoch != everyone)
        #expect(store.shown?.person == "ben")
        #expect(store.count?.rows == 1)

        // History leaving the screen ends the reads and keeps the plays,
        // which the same list reads again when History shows.
        let theirs = store.shown?.epoch
        store.cancel()
        #expect(store.shown?.epoch == theirs)
        await store.show(person: "ben")
        #expect(reads.people == [nil, "ben"])
        #expect(store.shown?.epoch == theirs)
        #expect(store.count?.rows == 1)
        store.cancel()
    }

    @MainActor
    @Test("cancelling a filter read keeps the last plays")
    func cancelledFilterKeepsDisplayedPlays() async {
        let reads = HistoryReads()
        let store = HistoryStore(
            library: reads.library(
                everyone: [play("One", by: "ana"), play("Two", by: "ben")],
                theirs: [play("Two", by: "ben")]
            ),
            onError: { Issue.record("Read failed: \($0)") }
        )
        defer { store.cancel() }
        await store.show(person: nil)
        let everyone = store.shown?.epoch

        let opening = Task { await store.show(person: "ben") }
        await reads.waitForPersonRead()
        #expect(reads.people == [nil, "ben"])
        opening.cancel()
        await opening.value

        #expect(store.shown?.epoch == everyone)
        #expect(store.count?.rows == 2)
    }
}

@Suite("History's words")
struct HistoryWordsTests {
    private let calendar = Calendar(identifier: .gregorian)

    @Test("a day's heading says Today, Yesterday, or the weekday and date")
    func dayHeadings() throws {
        let now = try #require(
            calendar.date(
                from: DateComponents(year: 2026, month: 10, day: 18, hour: 9)
            )
        )
        #expect(
            HistoryWords.day(
                BridgeDay(year: 2026, month: 10, day: 18),
                now: now,
                calendar: calendar
            ) == String(localized: "Today")
        )
        #expect(
            HistoryWords.day(
                BridgeDay(year: 2026, month: 10, day: 17),
                now: now,
                calendar: calendar
            ) == String(localized: "Yesterday")
        )
        let older = try #require(
            calendar.date(from: DateComponents(year: 2026, month: 10, day: 12))
        )
        #expect(
            HistoryWords.day(
                BridgeDay(year: 2026, month: 10, day: 12),
                now: now,
                calendar: calendar
            ) == older.formatted(date: .complete, time: .omitted)
        )
    }
}
