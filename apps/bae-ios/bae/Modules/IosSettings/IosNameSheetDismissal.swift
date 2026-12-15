import SwiftUI
import UIKit

/// A system dismissal can begin before SwiftUI's onDisappear and end with
/// either the sheet gone or the user back in it.
@MainActor
final class IosNameSheetDismissal {
    private enum Phase {
        case shown
        /// With the continuation of `waitForOutcome`, once one waits.
        case closing(CheckedContinuation<Bool, Never>?)
        case closed
    }

    private var phase = Phase.shown

    func begin() {
        if case .shown = phase { phase = .closing(nil) }
    }

    func finished(closed: Bool) {
        let ended = phase
        phase = closed ? .closed : .shown
        if case .closing(let waiting) = ended { waiting?.resume(returning: closed) }
    }

    /// Wait for a swipe in progress to finish or reverse. A result that
    /// arrives outside a dismissal already knows whether the sheet is gone.
    func waitForOutcome() async -> Bool {
        switch phase {
        case .shown: false
        case .closed: true
        case .closing: await withCheckedContinuation { phase = .closing($0) }
        }
    }

    struct Anchor: UIViewControllerRepresentable {
        let dismissal: IosNameSheetDismissal

        func makeUIViewController(context _: Context) -> Appearance {
            Appearance(dismissal: dismissal)
        }

        func updateUIViewController(_: Appearance, context _: Context) {}
    }

    final class Appearance: UIViewController {
        let dismissal: IosNameSheetDismissal

        init(dismissal: IosNameSheetDismissal) {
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
