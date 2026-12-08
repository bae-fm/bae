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
}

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
    private static func answering(_ value: String) -> PulledValues<String> {
        let answered = Answered()
        return PulledValues(read: {
            if answered.take() { try await Task.neverAnswers() }
            return value
        })
    }
}

/// Whether a read has answered, set by its first pull.
private final class Answered: Sendable {
    private let answered = Mutex(false)

    /// Whether an earlier pull answered; marks this one's answer.
    func take() -> Bool {
        answered.withLock { answered in
            defer { answered = true }
            return answered
        }
    }
}
