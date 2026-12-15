import BaeKit
import BaeKitViews
import SwiftUI

/// A row's trailing mark for an import waiting for the worker, which has no
/// progress to draw yet.
struct QueuedImportIcon: View {
    @CountsBody(QueuedImportIcon.self)
    private var countsBody

    /// The square the board draws the clock in.
    static let box: CGFloat = 12

    var body: some View {
        let waiting = String(localized: "Queued to import")
        Image(systemName: "clock")
            .themeIcon(.small)
            .frame(width: Self.box, height: Self.box)
            .foregroundStyle(Theme.textSecondary)
            .help(waiting)
            .accessibilityLabel(waiting)
            .countsLayout(countsBody)
    }
}
