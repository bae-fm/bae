import SwiftUI
import UIKit

/// Whether a sheet closed, for a write that ends after the sheet may have. A
/// system dismissal can begin before SwiftUI's onDisappear and end with
/// either the sheet gone or the person back in it. The sheet puts `Anchor`
/// behind its content.
@MainActor
public final class IosSheetDismissal {
    private enum Phase {
        case shown
        /// With the continuation of `waitForOutcome`, once one waits.
        case closing(CheckedContinuation<Bool, Never>?)
        case closed
    }

    private var phase = Phase.shown

    public init() {}

    public func begin() {
        if case .shown = phase { phase = .closing(nil) }
    }

    public func finished(closed: Bool) {
        let ended = phase
        phase = closed ? .closed : .shown
        if case .closing(let waiting) = ended { waiting?.resume(returning: closed) }
    }

    /// Wait for a swipe in progress to finish or reverse, then say whether the
    /// sheet closed. A result that arrives outside a dismissal already knows.
    public func waitForOutcome() async -> Bool {
        switch phase {
        case .shown: false
        case .closed: true
        case .closing: await withCheckedContinuation { phase = .closing($0) }
        }
    }

    public struct Anchor: UIViewControllerRepresentable {
        private let dismissal: IosSheetDismissal

        public init(dismissal: IosSheetDismissal) {
            self.dismissal = dismissal
        }

        public func makeUIViewController(context _: Context) -> UIViewController {
            Appearance(dismissal: dismissal)
        }

        public func updateUIViewController(_: UIViewController, context _: Context) {}
    }

    private final class Appearance: UIViewController {
        let dismissal: IosSheetDismissal

        init(dismissal: IosSheetDismissal) {
            self.dismissal = dismissal
            super.init(nibName: nil, bundle: nil)
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) { fatalError("init(coder:) is not used") }

        override func viewWillDisappear(_ animated: Bool) {
            super.viewWillDisappear(animated)
            dismissal.begin()
        }

        override func viewDidDisappear(_ animated: Bool) {
            super.viewDidDisappear(animated)
            dismissal.finished(closed: true)
        }

        override func viewDidAppear(_ animated: Bool) {
            super.viewDidAppear(animated)
            dismissal.finished(closed: false)
        }
    }
}
