import BaeKit
import SwiftUI

/// What launch found wrong that no library opening or closing changes: the
/// bundled Dropbox and OneDrive sign-in settings couldn't be read. Recorded
/// once, when the app launches, and kept for the run, apart from any
/// library's own failures, so neither hides the other.
public struct LaunchProblems: Equatable, Sendable {
    /// Why this build can't sign in to Dropbox or OneDrive.
    public let signInSettings: DisplayError?

    public static let none = LaunchProblems(signInSettings: nil)

    /// Each problem, as the Activity panel and the welcome list it.
    public var problems: [AppProblem] {
        guard let signInSettings else { return [] }
        return [
            AppProblem(
                id: .signInSettings,
                title: localizedCoreString(
                    "ui.load_error.sign_in_settings.title"
                ),
                advice: localizedCoreString(
                    "ui.load_error.sign_in_settings.line"
                ),
                error: signInSettings
            )
        ]
    }

    public init(signInSettings: DisplayError?) {
        self.signInSettings = signInSettings
    }
}
