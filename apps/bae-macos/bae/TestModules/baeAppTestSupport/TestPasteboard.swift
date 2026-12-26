import AppKit
import ObjectiveC

/// The test app's general pasteboard: one of its own, so that a run neither
/// changes nor reads the clipboard of the Mac's person.
@MainActor
enum TestPasteboard {
    private static let pasteboard = NSPasteboard.withUniqueName()

    /// Makes `NSPasteboard.general` answer the test app's pasteboard. The test
    /// bundles' principal class calls it before the first test.
    ///
    /// This replaces the class method `generalPasteboard`, which the app's
    /// copy buttons call, and so do AppKit's text editing and menus. No
    /// documented setting gives a process another general pasteboard.
    static func install() {
        guard
            let general = class_getClassMethod(
                NSPasteboard.self,
                #selector(getter: NSPasteboard.general)
            )
        else {
            preconditionFailure("NSPasteboard has no generalPasteboard")
        }
        let own = pasteboard
        let answer: @convention(block) (AnyClass) -> NSPasteboard = { _ in own }
        method_setImplementation(general, imp_implementationWithBlock(answer))
    }

    /// Removes the pasteboard from the pasteboard server, which would otherwise
    /// keep it after the process ends.
    static func release() {
        pasteboard.releaseGlobally()
    }
}
