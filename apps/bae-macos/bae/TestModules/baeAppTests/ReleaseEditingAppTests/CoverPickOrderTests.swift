import BaeKit
import BaeKitServices
import Foundation
import Observation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A candidate's cover save can download from its catalog while another is
/// asked for: core takes one candidate's picks one at a time, in the order the
/// person made them, so the later pick is the cover, and another candidate's
/// go on meanwhile.
@MainActor
@Suite("Order of a candidate's cover picks")
struct CoverPickOrderTests {
    /// Picks two covers for one candidate and then one for another, while core
    /// holds each answer. The first pick fails, which leaves the second to run.
    @Test("A candidate's cover picks reach core one at a time")
    func candidateCoverPicksKeepTheirOrder() async throws {
        let core = HeldPicks()
        let importer = Importer(setCandidateCover: { _, cover in
            try await core.ask(cover)
        })
        let (one, two) = (Data("one".utf8), Data("two".utf8))
        let first = BridgeCoverSelection.releaseImage(fileId: "first")
        let second = BridgeCoverSelection.releaseImage(fileId: "second")
        let other = BridgeCoverSelection.releaseImage(fileId: "other")

        let firstPick = Task {
            try await importer.setCandidateCover(one, first)
        }
        try await Wait.until { core.asked == [first] }
        let secondPick = Task {
            try await importer.setCandidateCover(one, second)
        }
        let otherPick = Task {
            try await importer.setCandidateCover(two, other)
        }
        try await Wait.until { core.asked.contains(other) }
        #expect(
            core.asked == [first, other],
            "The second pick did not wait for the first"
        )

        core.answer(first, with: .failure(Refused()))
        await #expect(throws: Refused.self) { try await firstPick.value }
        try await Wait.until { core.asked.contains(second) }
        core.answer(second, with: .success(()))
        core.answer(other, with: .success(()))
        try await secondPick.value
        try await otherPick.value
    }
}

private struct Refused: Error {}

/// Core's cover writes, each held until the test answers it.
@MainActor
@Observable
private final class HeldPicks {
    private(set) var asked: [BridgeCoverSelection] = []
    @ObservationIgnored
    private var held:
        [(BridgeCoverSelection, CheckedContinuation<Void, any Error>)] = []

    func ask(_ cover: BridgeCoverSelection) async throws {
        try await withCheckedThrowingContinuation { continuation in
            asked.append(cover)
            held.append((cover, continuation))
        }
    }

    func answer(
        _ cover: BridgeCoverSelection,
        with result: Result<Void, any Error>
    ) {
        guard let index = held.firstIndex(where: { $0.0 == cover }) else {
            Issue.record("Core holds no pick of \(cover)")
            return
        }
        held.remove(at: index).1.resume(with: result)
    }
}
