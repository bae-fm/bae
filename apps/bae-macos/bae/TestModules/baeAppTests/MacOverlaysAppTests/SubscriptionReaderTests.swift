import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A `SubscriptionReader` ends a read when its view leaves and when it asks for
/// another `id`.
@MainActor
@Suite("SubscriptionReader ends its reads")
struct SubscriptionReaderTests {
    @Test("A new id ends the earlier read")
    func aNewIdEndsTheEarlierRead() async throws {
        try await withReader { reads, _ in
            reads.shownId = 2
            try await Wait.until("the first read to end") {
                reads.ended.all.contains(1)
            }
            #expect(!reads.ended.all.contains(2))
        }
    }

    @Test("A reader whose view leaves ends its read")
    func aViewThatLeavesEndsItsRead() async throws {
        try await withReader { reads, _ in
            reads.shownId = nil
            try await Wait.until("the read to end") {
                reads.ended.all.contains(1)
            }
        }
    }

    @Test("A value the earlier read has ready after a new id is not drawn")
    func anEarlierReadsLateValueIsNotDrawn() async throws {
        try await withReader { reads, drawn in
            reads.shownId = 2
            try await Wait.until("the second read to be pulled") {
                reads.pulled.all.contains(2)
            }
            try reads.deliver("second", to: 2)
            try await Wait.until("the second value to be drawn") {
                drawn.all.last == "second"
            }

            let released = try reads.deliver("late", to: 1)
            // A reader that drops the value releases it, and one that takes
            // it draws it.
            try await Wait.until("the late value to be dropped or drawn") {
                released.value || drawn.all.last == "late"
            }

            #expect(drawn.all.last == "second", "drawn: \(drawn.all)")
        }
    }

    /// Hosts a reader that asks for id 1, and runs `body` once that read is
    /// pulled, with the reads and what the reader drew.
    private func withReader(
        _ body: @MainActor (HandReads, CallLog<String>) async throws -> Void
    ) async throws {
        let reads = HandReads()
        let drawn = CallLog<String>()
        defer { reads.answers.close() }
        try await SnapshotTestSupport.withHostedWindow(
            ReaderScreen(reads: reads, drawn: drawn),
            size: NSSize(width: 200, height: 100)
        ) { _, _ in
            try await Wait.until("the first read to be pulled") {
                reads.pulled.all.contains(1)
            }
            try await body(reads, drawn)
        }
    }
}

private struct ReaderScreen: View {
    let reads: HandReads
    let drawn: CallLog<String>

    var body: some View {
        if let id = reads.shownId {
            SubscriptionReader(
                id: id,
                subscribe: { reads.values(of: id) },
                content: { value in Text(words(of: value)) }
            )
        }
    }

    /// What the reader draws for `value`, recorded as it draws it.
    private func words(of value: Word?) -> String {
        let words = value?.text ?? "nothing"
        drawn.record(words)
        return words
    }
}

/// The id the screen's reader asks for, and the reads it makes. Cancelling a
/// read records its id and leaves its queue open, so the read still answers
/// what the test delivers, as a value already on its way does.
@MainActor
@Observable
private final class HandReads {
    /// `nil` while the screen shows no reader.
    var shownId: Int? = 1
    let pulled = CallLog<Int>()
    let ended = CallLog<Int>()
    @ObservationIgnored
    let answers = OwedAnswers()
    @ObservationIgnored
    private var queues: [Int: PullQueue<Word>] = [:]

    func values(of id: Int) -> PulledValues<Word> {
        let queue = PullQueue<Word>(
            line: answers,
            arguments: .of("\(id)"),
            owesFirstAnswer: true
        )
        queues[id] = queue
        return PulledValues(
            read: {
                self.pulled.record(id)
                return try await queue.next()
            },
            cancel: { self.ended.record(id) }
        )
    }

    /// Delivers `text` to read `id`, and returns whether the delivered value
    /// has been released.
    @discardableResult
    func deliver(_ text: String, to id: Int) throws -> Recorded<Bool> {
        let word = Word(text: text)
        let released = Wait.release(of: word)
        try #require(queues[id]).deliver(word)
        return released
    }
}

/// A value a read answers: an object, so that a test can wait for its release.
private final class Word: Sendable {
    let text: String

    init(text: String) {
        self.text = text
    }
}
