import BaeKit
import BaeKitViews
import SwiftUI

/// One catalog that a typed search still waits on, set in from the results'
/// edge: a spinner while it searches, a warning with its Retry once it failed.
struct MacSearchSourceLine: View {
    @CountsBody(MacSearchSourceLine.self)
    private var countsBody

    enum Status {
        case searching
        /// The catalog did not answer; `reason` shows on hover.
        case failed(reason: String)
    }

    let catalog: String
    let status: Status
    let onRetry: () -> Void

    var body: some View {
        Group {
            switch status {
            case .searching:
                HStack(spacing: ThemeSpace.compact) {
                    MacSpinner.sized(ThemeIcon.small.size)
                    Text(
                        "Searching \(catalog)…",
                        comment:
                            "Find online, under a typed search's results: a catalog still searching; the argument is the catalog's name."
                    )
                    .foregroundStyle(Theme.textTertiary)
                }
            case .failed(let reason):
                HStack(spacing: ThemeSpace.compact) {
                    StatusGlyph(.warning, name: Text("Failed"))
                    Text(catalog)
                        .foregroundStyle(Theme.textTertiary)
                        .help(reason)
                    MacButton("Retry", kind: .plain, action: onRetry)
                        .accent()
                }
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textSecondary)
        .padding(.leading, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
