import BaeKit
import Testing

@testable import bae

@MainActor
@Suite("Library shutdown coordinator")
struct LibraryShutdownCoordinatorTests {
    @Test("a failed shutdown gives every waiter its failure")
    func failedShutdownIsShared() async {
        let coordinator = LibraryShutdownCoordinator<TestOwner>()
        let owner = TestOwner()
        let calls = CallCount()
        let failure = DisplayError(line: "Something went wrong.")

        let first = coordinator.begin(for: owner, counting: nil) {
            await calls.increment()
            return failure
        }
        let second = coordinator.begin(for: owner, counting: nil) {
            Issue.record("the shared shutdown operation ran twice")
            return nil
        }

        #expect(first.started)
        #expect(!second.started)
        #expect(await first.task.value == failure)
        #expect(await second.task.value == failure)
        #expect(await calls.value == 1)
    }

    @Test("the coordinator records which library is shutting down")
    func tracksPendingOwner() async {
        let coordinator = LibraryShutdownCoordinator<TestOwner>()
        let firstOwner = TestOwner()
        let secondOwner = TestOwner()
        let gate = AsyncGate()

        let attempt = coordinator.begin(for: firstOwner, counting: nil) {
            await gate.wait()
            return nil
        }

        #expect(coordinator.hasPendingShutdown(for: firstOwner))
        #expect(!coordinator.hasPendingShutdown(for: secondOwner))
        await gate.open()
        #expect(await attempt.task.value == nil)
        coordinator.finish(for: firstOwner)
        #expect(!coordinator.hasPendingShutdown(for: firstOwner))
    }
}

private final class TestOwner: @unchecked Sendable {}

private actor CallCount {
    private(set) var value = 0

    func increment() {
        value += 1
    }
}

private actor AsyncGate {
    private var isOpen = false
    private var continuation: CheckedContinuation<Void, Never>?

    func wait() async {
        if isOpen { return }
        await withCheckedContinuation { continuation in
            self.continuation = continuation
        }
    }

    func open() {
        isOpen = true
        continuation?.resume()
        continuation = nil
    }
}
