import BaeKit
import SwiftUI
import Synchronization
import XCTest

@testable import bae

/// A view's live read, which the read container opens again for each key.
final class LiveReadContainerTests: XCTestCase {
    /// A new key opens the key's read, which the screen then shows: the
    /// task SwiftUI ends for the old key, whose end comes after the new
    /// key's task has begun, stops only the old key's read.
    @MainActor
    func testANewKeyShowsTheNewKeysRead() async throws {
        let screen = try await HostedScreen.view(KeyedRead(), for: self)
        _ = try await screen.element(.text("Read 0"))
        try await screen.tap(.button("Next key"))
        _ = try await screen.element(.text("Read 1"))
    }

    /// Retry on a failed read opens the read again, which the screen then
    /// shows.
    @MainActor
    func testRetryShowsTheReadOpenedAgain() async throws {
        let screen = try await HostedScreen.view(RetriedRead(), for: self)
        try await screen.tap(.button("Retry"))
        _ = try await screen.element(.text("Read again"))
    }
}

/// A read container over a read that fails when it first opens and
/// answers once when it opens again.
private struct RetriedRead: View {
    @State
    private var opened = Repeats()

    var body: some View {
        LiveReadContainer(open: { [opened] in
            opened.seen() ? KeyedRead.answering("Read again") : RetriedRead.failing
        }) { state, retry in
            switch state {
            case .reading: Text("Reading")
            case .read(let value): Text(value)
            case .failed: Button("Retry", action: retry)
            }
        }
    }

    /// A read that fails, then waits until it ends.
    private static var failing: PulledValues<String> {
        let pulled = Repeats()
        return PulledValues(read: {
            if pulled.seen() { try await Task.neverAnswers() }
            throw ReadFailed()
        })
    }
}

/// The failure of a read that `RetriedRead` opens first.
private struct ReadFailed: Error {}

/// A read container whose key Next key moves on, over a read that answers
/// its key once and then nothing more.
private struct KeyedRead: View {
    @State
    private var key = 0

    var body: some View {
        VStack {
            Button("Next key") { key += 1 }
            LiveReadContainer(key: key, open: { [key] in KeyedRead.answering("Read \(key)") }) {
                state,
                _ in
                switch state {
                case .reading: Text("Reading")
                case .read(let value): Text(value)
                case .failed: Text("Failed")
                }
            }
        }
    }

    /// A read that answers `value`, then waits until it ends.
    static func answering(_ value: String) -> PulledValues<String> {
        let pulled = Repeats()
        return PulledValues(read: {
            if pulled.seen() { try await Task.neverAnswers() }
            return value
        })
    }
}

/// Whether a call, such as a read's pull, came before.
private final class Repeats: Sendable {
    private let called = Mutex(false)

    /// Whether an earlier call came; marks this one.
    func seen() -> Bool {
        called.withLock { called in
            defer { called = true }
            return called
        }
    }
}
