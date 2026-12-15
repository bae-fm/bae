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
                    MacSpinner.glyph
                    Text(
                        "Searching \(catalog)…",
                        comment:
                            "Find online, under a typed search's results: a catalog still searching; the argument is the catalog's name."
                    )
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
                }
            case .failed(let reason):
                HStack(spacing: ThemeSpace.compact) {
                    StatusGlyph(
                        .warning,
                        textSize: .detail,
                        name: Text("Failed")
                    )
                    Text(catalog)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textTertiary)
                        .help(reason)
                    MacButton(kind: .plain, action: onRetry) {
                        Text("Retry").themeText(.detail)
                    }
                    .accent()
                }
            }
        }
        .padding(.leading, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
