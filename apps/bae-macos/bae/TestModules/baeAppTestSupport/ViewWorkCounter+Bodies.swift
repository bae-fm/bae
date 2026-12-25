import BaeKit
import BaeKitViews
import Testing

extension ViewWorkCounter {
    /// How many times the views named `view` (`work(of:)`) have run their
    /// bodies in the window. Fails the test when no such view has run its
    /// body there, as when the name is wrong.
    func bodies(of view: String) throws -> Int {
        try #require(
            work(of: view),
            "no view named \(view) ran its body in the window"
        )
        .bodies
    }

    /// How many times each view that ran its body in the interaction ran it.
    var bodyRuns: [String: Int] {
        allWork.mapValues(\.bodies).filter { $0.value > 0 }
    }
}
