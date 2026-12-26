#if canImport(AppKit)
    import Foundation

    /// Runs work once SwiftUI's update has ended, and before Core Animation
    /// commits the frame that shows it.
    ///
    /// SwiftUI updates its views, and Core Animation commits them, as the main
    /// run loop is about to wait. The run loop calls an observer that is added
    /// meanwhile in its next turn, a frame late, so this one is there from the
    /// start.
    @MainActor
    final class BeforeCommit {
        private var work: (() -> Void)?

        init() {
            // Core Animation's own observer has order 2,000,000.
            let observer = CFRunLoopObserverCreateWithHandler(
                nil,
                CFRunLoopActivity.beforeWaiting.rawValue,
                true,
                1_999_999
            ) { [weak self] observer, _ in
                MainActor.assumeIsolated {
                    guard let self else {
                        CFRunLoopObserverInvalidate(observer)
                        return
                    }
                    guard let work = self.work else { return }
                    self.work = nil
                    work()
                }
            }
            CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
        }

        func run(_ work: @escaping () -> Void) {
            self.work = work
        }

        func cancel() {
            work = nil
        }
    }
#endif
