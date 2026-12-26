import FakeCore
import Testing

@Suite("ManualClock")
struct ManualClockTests {
    /// What a wait for the first sleep throws when no sleep begins: each test
    /// gives the wait no time, so it ends at once.
    private func waitForFirstSleep(on clock: ManualClock) async -> String? {
        let error = await #expect(throws: ManualClock.SleepNotBegun.self) {
            try await clock.untilSleeps(
                begun: 1,
                within: .zero,
                file: "Test.swift",
                line: 7
            )
        }
        return error?.description
    }

    private func notBegun(cancelled: Int, pastDeadline: Int) -> String {
        "Test.swift:7: sleep 1 did not begin on the manual clock within "
            + "0.0 seconds. Sleeps begun: 0. Waiting now: 0. Asked for by a "
            + "cancelled task: \(cancelled). Asked for after their deadline: "
            + "\(pastDeadline)."
    }

    @Test("a wait for a sleep that nobody asks for fails and says so")
    func waitWithNoSleepFails() async {
        let said = await waitForFirstSleep(on: ManualClock())

        #expect(said == notBegun(cancelled: 0, pastDeadline: 0))
    }

    @Test("a cancelled task's sleep is counted apart from the sleeps begun")
    func cancelledTasksSleepIsNotBegun() async {
        let clock = ManualClock()
        let sleeper = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            try await clock.sleep(for: .seconds(1))
        }
        await #expect(throws: CancellationError.self) {
            try await sleeper.value
        }

        let said = await waitForFirstSleep(on: clock)

        #expect(said == notBegun(cancelled: 1, pastDeadline: 0))
    }

    @Test("a sleep past its deadline is counted apart from the sleeps begun")
    func sleepPastItsDeadlineIsNotBegun() async throws {
        let clock = ManualClock()
        try await clock.sleep(until: clock.now, tolerance: nil)

        let said = await waitForFirstSleep(on: clock)

        #expect(said == notBegun(cancelled: 0, pastDeadline: 1))
    }

    @Test("a wait for a pending sleep fails when none waits")
    func waitForPendingSleepFails() async {
        let error = await #expect(throws: ManualClock.SleepNotBegun.self) {
            try await ManualClock()
                .untilSleepIsPending(
                    within: .zero,
                    file: "Test.swift",
                    line: 7
                )
        }

        #expect(
            error?.description
                .hasPrefix(
                    "Test.swift:7: no sleep was waiting on the manual clock"
                ) == true
        )
    }

    @Test("a wait returns once the sleep begins")
    func waitReturnsWhenTheSleepBegins() async throws {
        let clock = ManualClock()
        let sleeper = Task { try await clock.sleep(for: .seconds(1)) }

        try await clock.untilSleeps(begun: 1)

        clock.advance(by: .seconds(1))
        try await sleeper.value
    }

    @Test("a wait whose task is cancelled throws the cancellation")
    func cancelledWaitThrows() async {
        let clock = ManualClock()
        let waiting = Task { try await clock.untilSleeps(begun: 1) }

        waiting.cancel()

        await #expect(throws: CancellationError.self) {
            try await waiting.value
        }
    }
}
