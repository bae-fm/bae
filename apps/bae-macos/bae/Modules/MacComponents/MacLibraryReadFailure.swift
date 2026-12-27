import BaeKit
import BaeKitViews
import SwiftUI

/// What a screen shows in the place of what a failed read of the library would
/// have shown.
public struct MacLibraryReadFailure: View {
    @CountsBody(MacLibraryReadFailure.self)
    private var countsBody

    private let error: DisplayError
    private let retry: ErrorAction?

    /// `retry` is nil where the screen offers no Retry.
    public init(error: DisplayError, retry: ErrorAction?) {
        self.error = error
        self.retry = retry
    }

    public var body: some View {
        MacNotice(
            title: String(localized: "Could not read your library"),
            advice: nil,
            error: error,
            look: .centered,
            action: retry
        )
        .countsLayout(countsBody)
    }
}
