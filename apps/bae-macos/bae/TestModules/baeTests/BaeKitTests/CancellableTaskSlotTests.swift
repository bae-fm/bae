import BaeKit
import BaeKitConcurrency
import Foundation
import Testing

@testable import baeTestSupport

/// Exercises `CancellableTaskSlot`'s supersede and delivery semantics: a new
/// run cancels the one in flight, the slot routes a value to `onSuccess` and
/// an error to `onError`, and a cancelled run delivers neither, however its
/// work ended.
@MainActor
@Suite("CancellableTaskSlot")
struct CancellableTaskSlotTests {
    private struct WorkError: Error {}

    @Test("a replaced run whose work has a value delivers nothing")
    func replacedRunDropsValue() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()
        let started = FetchGate()
        let replaced = FetchGate()

        slot.replace(
            "first",
            work: { () -> Int in
                await started.open()
                await replaced.pass()
                return 1
            },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        let first = slot.latest
        await started.pass()

        slot.replace(
            "second",
            work: { 2 },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await replaced.open()
        await first?.value
        await slot.latest?.value

        #expect(recorder.successes == [2])
        #expect(recorder.errors.isEmpty)
    }

    @Test("a replaced run whose work throws delivers no error")
    func replacedRunDropsError() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()
        let started = FetchGate()
        let replaced = FetchGate()

        slot.replace(
            "first",
            work: { () -> Int in
                await started.open()
                await replaced.pass()
                throw WorkError()
            },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        let first = slot.latest
        await started.pass()

        slot.replace(
            "second",
            work: { 2 },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await replaced.open()
        await first?.value
        await slot.latest?.value

        #expect(recorder.successes == [2])
        #expect(recorder.errors.isEmpty)
    }

    @Test("the slot delivers the work's value to onSuccess")
    func deliversValue() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()

        slot.replace(
            "value",
            work: { 7 },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await slot.latest?.value

        #expect(recorder.successes == [7])
        #expect(recorder.errors.isEmpty)
    }

    @Test("the slot routes a thrown error to onError")
    func routesError() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()

        slot.replace(
            "error",
            work: { () -> Int in throw WorkError() },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await slot.latest?.value

        #expect(recorder.successes.isEmpty)
        #expect(recorder.errors.count == 1)
        #expect(recorder.errors.first is WorkError)
    }

    @Test("cancelling a parked run swallows both callbacks")
    func cancelSwallowsCallbacks() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()
        let started = FetchGate()
        let cancelled = FetchGate()

        slot.replace(
            "parked",
            work: { () -> Int in
                await started.open()
                await cancelled.pass()
                return 1
            },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await started.pass()

        slot.cancel()
        await cancelled.open()
        await slot.latest?.value

        #expect(recorder.successes.isEmpty)
        #expect(recorder.errors.isEmpty)
    }

    @Test("cancel with nothing in flight is a no-op and leaves the slot usable")
    func cancelWithNothingInFlight() async {
        let slot = CancellableTaskSlot()
        let recorder = Recorder()

        slot.cancel()

        slot.replace(
            "after-cancel",
            work: { 5 },
            onSuccess: { recorder.succeed($0) },
            onError: { recorder.fail($0) }
        )
        await slot.latest?.value

        #expect(recorder.successes == [5])
    }

    // MARK: - Fixtures

    /// Collects the slot's callbacks on the main actor.
    @MainActor
    private final class Recorder {
        private(set) var successes: [Int] = []
        private(set) var errors: [Error] = []

        func succeed(_ value: Int) {
            successes.append(value)
        }

        func fail(_ error: Error) {
            errors.append(error)
        }
    }
}
