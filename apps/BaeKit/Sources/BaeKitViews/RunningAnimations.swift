import BaeKit
import BaeKitStore
import SwiftUI

#if os(macOS)
    import AppKit
#endif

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

/// Commits the Core Animation animations that `body` adds in one transaction,
/// and calls `completion` once Core Animation has ended each of them. Core
/// Animation reports the end only once it next renders the animated layers,
/// which can come well after the animations' end time. A debug build counts
/// the transaction from its commit until `completion` has run
/// (`RunningAnimations`), so a test that waits for the app to settle also
/// waits for the work `completion` does. Every Core Animation transaction
/// with a completion of the Mac app, the iOS app and BaeKit commits here,
/// and the hook check refuses a bare `CATransaction.setCompletionBlock`.
@MainActor
public func commitCountedTransaction(
    _ body: () -> Void,
    completion: @escaping @MainActor () -> Void
) {
    #if DEBUG
        RunningAnimations.motionStarts()
    #endif
    CATransaction.begin()
    CATransaction.setCompletionBlock {
        MainActor.assumeIsolated {
            completion()
            #if DEBUG
                RunningAnimations.motionEnded()
            #endif
        }
    }
    body()
    CATransaction.commit()
}

#if os(macOS)
    /// Runs `changes` in an AppKit animation group, in which a view's
    /// animator moves what it changes. A debug build counts the group until
    /// AppKit ends it (`RunningAnimations`), so a test that waits for the app
    /// to settle also waits until the view stands still.
    @MainActor
    public func runCountedAnimationGroup(_ changes: () -> Void) {
        #if DEBUG
            RunningAnimations.motionStarts()
        #endif
        NSAnimationContext.runAnimationGroup { _ in
            changes()
        } completionHandler: {
            #if DEBUG
                MainActor.assumeIsolated { RunningAnimations.motionEnded() }
            #endif
        }
    }
#endif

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
    /// The animations of the process that have not ended, which a test waits
    /// to reach zero before it reads what an interaction did: the SwiftUI
    /// animations that SwiftUI has not yet removed, the Core Animation
    /// transactions whose completion has not yet run, and the AppKit
    /// animation groups that AppKit has not yet ended. Only
    /// `withCountedAnimation`, `countedAnimation`,
    /// `commitCountedTransaction` and `runCountedAnimationGroup` change it.
    public enum RunningAnimations {
        private static let running = Recorded(0)

        /// The animations started and not yet ended.
        public static var count: Int { running.value }

        /// Counts a Core Animation transaction from its commit until its
        /// completion has run, or an AppKit animation group from its start
        /// until AppKit ends it (`motionEnded`).
        static func motionStarts() {
            running.change { $0 += 1 }
        }

        /// What `motionStarts` counted has ended.
        static func motionEnded() {
            running.change { $0 -= 1 }
        }

        /// Counts `transaction`'s animation until SwiftUI removes it.
        static func count(in transaction: inout Transaction) {
            running.change { $0 += 1 }
            transaction.addAnimationCompletion(criteria: .removed) {
                running.change { $0 -= 1 }
            }
        }
    }
#endif
