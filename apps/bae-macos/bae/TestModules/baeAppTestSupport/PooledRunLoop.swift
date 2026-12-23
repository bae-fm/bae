import AppKit

/// Runs the main run loop while a hosted window is open, with an autorelease
/// pool for each event and each turn, as `NSApplication` has when it runs the
/// app.
///
/// Without it, XCTest's waiter runs the loop while a Swift Testing test
/// waits, inside a pool that drains only when the whole run ends. A window
/// that AppKit autoreleases there outlives its test, and AppKit does so with
/// windows that have no part in what it handles:
///
/// - An event of the window server, of the app becoming active or of the
///   pointer's tracking autoreleases the window it names.
/// - SwiftUI lets a closed sheet's window go with a block of the run loop,
///   which the loop lets go outside the pool it calls the block in. As the
///   window goes, AppKit takes it out of the app's tables of windows, and the
///   tables autorelease the other windows they read. Which ones they read
///   depends on the windows' numbers, so it differs from run to run.
@MainActor
enum PooledRunLoop {
    /// How many hosted windows are open.
    private static var windows = 0
    private static var running = false

    /// Returns once this loop runs in place of XCTest's, which it does until
    /// each `begin` has had its `end`.
    static func begin() async {
        windows += 1
        guard !running else { return }
        running = true
        // The loop starts from a block of the run loop: started from a task,
        // it would run inside the main queue's work and hold up the rest of
        // that queue.
        await withCheckedContinuation { started in
            CFRunLoopPerformBlock(
                CFRunLoopGetMain(),
                CFRunLoopMode.defaultMode.rawValue
            ) {
                MainActor.assumeIsolated {
                    started.resume()
                    while windows > 0 { turn() }
                    running = false
                }
            }
            CFRunLoopWakeUp(CFRunLoopGetMain())
        }
    }

    static func end() {
        windows -= 1
    }

    /// Sends the app each event that waits, then runs the loop until it has
    /// handled a source, as a turn of XCTest's waiter does.
    private static func turn() {
        while autoreleasepool(invoking: sendNextEvent) {}
        autoreleasepool {
            // Taking an event is what brings the next ones from the window
            // server, so a turn with no source to handle ends too.
            _ = CFRunLoopRunInMode(.defaultMode, 0.1, true)
        }
    }

    /// Whether an event waited.
    private static func sendNextEvent() -> Bool {
        guard
            let event = NSApp.nextEvent(
                matching: .any,
                until: nil,
                inMode: .default,
                dequeue: true
            )
        else { return false }
        NSApp.sendEvent(event)
        return true
    }
}
