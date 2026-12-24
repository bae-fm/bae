import BaeKit
import BaeKitViews
import MacServices

/// What the notice of a failed step shows, on the welcome and reset screens.
extension LoadError {
    /// The line under the notice's title: what the person can do next, or,
    /// where the notice offers Sign in again, the error's line, which names
    /// the provider this Mac is signed out of.
    var noticeLine: String? {
        offersSignIn ? error.line : step.advice
    }

    /// The notice's button, which runs `retry`: Sign in again, or Retry
    /// where making the same call again can get past the failure.
    func noticeAction(
        _ retry: @escaping (LoadError) -> Void
    ) -> ErrorAction? {
        if offersSignIn {
            ErrorAction("Sign in again…") { retry(self) }
        }
        else if offersRetry {
            ErrorAction("Retry") { retry(self) }
        }
        else {
            nil
        }
    }
}
