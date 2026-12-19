import BaeKit
import BaeKitViews
import SwiftUI

/// The notice that Discogs is not among the sources Find online can ask,
/// shown above both sections because it holds for each of them.
struct FindOnlineDiscogsBar: View, Equatable {
    @CountsBody(FindOnlineDiscogsBar.self)
    private var countsBody

    /// Open settings on the Discogs page.
    let onOpenSettings: () -> Void
    /// Put the bar away for the rest of this run of the app.
    let onDismiss: () -> Void

    /// Every bar shows the same words, and its two actions open the same
    /// settings page and put away the same bar, so SwiftUI can skip the body
    /// of the bar when the pane runs its own.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        true
    }

    private var discogs: String {
        bridgeCatalogName(catalog: .discogs)
    }

    var body: some View {
        MacNotice(
            title: String(localized: "Add \(discogs) to find more pressings"),
            advice: String(
                localized:
                    "Many regional releases, reissues and vinyl pressings are only on \(discogs). Tokens are free: create one in your \(discogs) account settings."
            ),
            error: nil,
            tone: .info,
            action: ErrorAction("Open settings", perform: onOpenSettings),
            onDismiss: onDismiss
        )
        // The pane's other rows never take the room the notice's words need.
        .fixedSize(horizontal: false, vertical: true)
        .padding(ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
