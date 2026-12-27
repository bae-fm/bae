import AppKit
import ObjectiveC

/// The Mac's pointer as the test app hears of it: always shown.
///
/// AppKit hides the pointer as someone types into a text field, until the
/// mouse moves. The window server keeps one answer for the whole Mac, so the
/// typing of another run's test, or of the Mac's person, hides it for this run
/// too. While it is hidden, SwiftUI drops each enter event and each move, and
/// a test's hover changes nothing.
@MainActor
enum ShownPointer {
    /// Makes AppKit answer that the pointer is not hidden. The test bundles'
    /// principal class calls it before the first test.
    ///
    /// This replaces the private class method `+[NSCursor _isHidden]`, which
    /// SwiftUI's hosting view asks before it hovers a view. No documented
    /// setting gives a process an answer of its own, and a hover cannot show
    /// the pointer first: the window server ignores
    /// `NSCursor.setHiddenUntilMouseMoves` from an app that is not active.
    static func install() {
        guard
            let isHidden = class_getClassMethod(
                NSCursor.self,
                NSSelectorFromString("_isHidden")
            )
        else {
            preconditionFailure("NSCursor has no _isHidden")
        }
        let answer: @convention(block) (AnyClass) -> Bool = { _ in false }
        method_setImplementation(isHidden, imp_implementationWithBlock(answer))
    }
}
