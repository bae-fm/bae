import UIKit

/// The keyboard of the app that runs the hosted tests. The simulator's covers
/// more than a third of the screen, and the iPhone app on a Mac, where the
/// person types on the Mac's own keyboard, shows a bar 44 points tall in its
/// place. Each shows and hides in turns of the run loop of its own, before or
/// after the app has settled, and the screens lay out again each time.
@MainActor
enum HostedKeyboard {
    struct NotFound: Error, CustomStringConvertible {
        let method: String

        var description: String {
            "UIKit has no -[UIKeyboardImpl \(method)], so the hosted tests cannot keep the "
                + "keyboard off the screen."
        }
    }

    /// Keeps the keyboard and its bar off the screen until the app ends.
    /// UIKit has no public way to ask for that, so this replaces the private
    /// methods that decide it: whether a hardware keyboard takes the
    /// keyboard's place, with or without one attached, and whether the bar is
    /// left out. The replacement stores nothing on the device, which other
    /// tests use, where UIKit's own setting for the keyboard would stay.
    static func keepOffScreen() throws {
        for method in ["_shouldMinimizeForHardwareKeyboard", "_shouldSuppressAssistantBar"] {
            guard let keyboard = NSClassFromString("UIKeyboardImpl"),
                let decides = class_getInstanceMethod(keyboard, NSSelectorFromString(method))
            else { throw NotFound(method: method) }
            let always: @convention(block) (AnyObject) -> Bool = { _ in true }
            method_setImplementation(decides, imp_implementationWithBlock(always))
        }
    }
}
