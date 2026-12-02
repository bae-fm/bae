import ObjectiveC
import XCTest

/// XCUITest waits for the app under test to go idle before and after every
/// click, scroll and query, and the grid's tests lose one to two seconds to
/// each wait. The grid tests wait on the app's own events instead (the app
/// writes one when a change has finished showing, `MotionRecording`), which
/// is the exact moment they need, so this bundle's runs skip XCUITest's wait.
/// XCUITest offers no setting for it: the waits are methods of its
/// application process object, and this replaces each with one that returns
/// at once.
enum QuiescenceSkip {
    /// Replaces the waits once for the whole run; later calls do nothing.
    static let installed: Void = {
        var replaced: [String] = []
        for name in ["XCUIApplicationProcess", "XCUIApplicationImpl"] {
            guard let type = NSClassFromString(name) else { continue }
            var count: UInt32 = 0
            guard let methods = class_copyMethodList(type, &count) else {
                continue
            }
            defer { free(methods) }
            for index in 0..<Int(count) {
                let method = methods[index]
                let selector = method_getName(method)
                let text = NSStringFromSelector(selector)
                guard text.lowercased().contains("waitforquiescence") else {
                    continue
                }
                let encoding = method_copyReturnType(method)
                defer { free(encoding) }
                guard encoding.pointee == UInt8(ascii: "v") else { continue }
                let skip: @convention(block) (AnyObject) -> Void = { _ in }
                method_setImplementation(
                    method,
                    imp_implementationWithBlock(skip)
                )
                replaced.append("\(name) \(text)")
            }
        }
        print("QUIESCENCE replaced: \(replaced)")
    }()
}
