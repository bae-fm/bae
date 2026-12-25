import AppKit

/// Runs the main run loop while a test hosts a window or takes its turn in the
/// host app (`GridHost.alone`), with an autorelease pool for each event and
/// each turn, as `NSApplication` has when it runs the app.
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
    /// How many calls of `begin` have had no `end`.
    private static var begun = 0
    private static var running = false

    /// Returns once this loop runs in place of XCTest's, which it does until
    /// each `begin` has had its `end`.
    static func begin() async {
        begun += 1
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
                    while begun > 0 { turn() }
                    running = false
                }
            }
            CFRunLoopWakeUp(CFRunLoopGetMain())
        }
    }

    static func end() {
        begun -= 1
    }

    /// Sends the app each event that waits, then runs the loop until it has
    /// handled a source. An event's arrival is one, and so is main actor work,
    /// such as a test's call of `end`.
    private static func turn() {
        while autoreleasepool(invoking: sendNextEvent) {}
        autoreleasepool {
            _ = RunLoop.main.run(mode: .default, before: .distantFuture)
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
