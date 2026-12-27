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
#else
    import UIKit

    /// Runs work once SwiftUI's update has ended, and before Core Animation
    /// commits the frame that shows it.
    ///
    /// SwiftUI can update its views as the hosting view around them lays out,
    /// which can be within Core Animation's commit, too late for a run loop
    /// observer. A layout goes on to the views inside once a view has laid
    /// out, so the work runs as a view in the scroll view does.
    @MainActor
    final class BeforeCommit {
        private let view = WorkingView()

        /// Run the work in the layouts of `scrollView`.
        func join(_ scrollView: UIScrollView) {
            scrollView.addSubview(view)
        }

        func run(_ work: @escaping () -> Void) {
            view.work = work
            view.setNeedsLayout()
        }

        func cancel() {
            view.work = nil
        }
    }

    /// A view that shows nothing and runs `work` as it lays out.
    private final class WorkingView: UIView {
        var work: (() -> Void)?

        init() {
            super.init(frame: .zero)
            isUserInteractionEnabled = false
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) { nil }

        override func layoutSubviews() {
            super.layoutSubviews()
            guard let work else { return }
            self.work = nil
            work()
        }
    }
#endif
