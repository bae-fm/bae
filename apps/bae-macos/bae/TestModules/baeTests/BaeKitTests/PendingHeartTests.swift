import BaeKitServices
import BaeKitStore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct PendingHeartTests {
    @Test("A target keeps one pending heart until the write returns")
    func aTargetKeepsOnePendingHeartUntilTheWriteReturns() async throws {
        let unanswered = UnansweredCount()
        let pending = PendingHeart()
        let (returns, write) = AsyncStream.makeStream(of: Void.self)
        var written: [Bool] = []
        pending.choose(true, counting: unanswered) { hearted in
            written.append(hearted)
            for await _ in returns {}
        }
        pending.choose(false, counting: unanswered) { _ in
            Issue.record("A second write started before the first returned")
        }
        #expect(pending.choice == true)
        #expect(unanswered.value == 1)

        write.finish()
        try await Wait.until {
            pending.choice == nil && unanswered.value == 0
        }
        #expect(written == [true])
    }
}
