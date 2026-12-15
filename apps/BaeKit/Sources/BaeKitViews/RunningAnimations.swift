import BaeKit
import BaeKitStore
import SwiftUI

/// Runs `body` with `animation`, as `withAnimation` does, and calls
/// `completion` once the animation is logically complete. A debug build
/// counts the animation from its start until SwiftUI removes it
/// (`RunningAnimations`), so a test knows when the views it moves stand
/// still. Every SwiftUI animation of the Mac app and BaeKit starts here or
/// through `countedAnimation(_:value:)`, and the hook check refuses a bare
/// `withAnimation` or `animation(_:value:)`.
@discardableResult
public func withCountedAnimation<Result>(
    _ animation: Animation?,
    _ body: () throws -> Result,
    completion: (() -> Void)? = nil
) rethrows -> Result {
    var transaction = Transaction(animation: animation)
    #if DEBUG
        if animation != nil {
            RunningAnimations.count(in: &transaction)
        }
    #endif
    if let completion {
        transaction.addAnimationCompletion(completion)
    }
    return try withTransaction(transaction, body)
}

/// Runs `body` with `animation`, which repeats until its view goes, such as a
/// placeholder's pulse. No count sees it, so it never keeps a test from
/// seeing the app settled.
public func withRepeatingAnimation<Result>(
    _ animation: Animation,
    _ body: () throws -> Result
) rethrows -> Result {
    try withTransaction(Transaction(animation: animation), body)
}

extension View {
    /// Animates the changes of this view with `animation` when `value`
    /// changes, as `animation(_:value:)` does. A debug build counts each
    /// such animation until SwiftUI removes it (`withCountedAnimation`).
    public func countedAnimation<Value: Equatable>(
        _ animation: Animation?,
        value: Value
    ) -> some View {
        transaction(value: value) { transaction in
            // A transition's first phase turns new animations off.
            guard !transaction.disablesAnimations else { return }
            transaction.animation = animation
            #if DEBUG
                if animation != nil {
                    RunningAnimations.count(in: &transaction)
                }
            #endif
        }
    }
}

#if DEBUG
    /// The SwiftUI animations of the process that SwiftUI has not yet
    /// removed, which a test waits to reach zero before it reads what an
    /// interaction did. Only `withCountedAnimation` and `countedAnimation`
    /// change it.
    public enum RunningAnimations {
        private static let running = Recorded(0)

        /// The animations started and not yet removed.
        public static var count: Int { running.value }

        /// Counts `transaction`'s animation until SwiftUI removes it.
        static func count(in transaction: inout Transaction) {
            running.change { $0 += 1 }
            transaction.addAnimationCompletion(criteria: .removed) {
                running.change { $0 -= 1 }
            }
        }
    }
#endif
