import BaeKit
import Testing

@testable import bae

/// A close that failed still closed the library, so its notice says so: a
/// close before a restore goes on to the restore, and any other close offers
/// nothing to run again.
struct CloseFailureFixTests {
    private let broken = DisplayError(
        line: "Something went wrong.",
        detail: "stopping sync panicked"
    )

    @Test("a failed close before a restore goes on to the restore")
    func restoreClose() {
        let failure = LoadError(.restoreClose(libraryId: "library"), broken)
        #expect(failure.fix == .restore)
        #expect(failure.step.line != nil)
    }

    @Test("a failed close offers nothing to run again")
    func shutdown() {
        let failure = LoadError(.shutdown, broken)
        #expect(failure.fix == nil)
        #expect(failure.step.line != nil)
    }
}
