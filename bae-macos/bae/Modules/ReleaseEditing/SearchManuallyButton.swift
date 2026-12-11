import BaeKit
import BaeKitViews
import SwiftUI

/// Opens the search with the cursor in its first field, for a section with
/// nothing to pick from.
struct SearchManuallyButton: View {
    @CountsBody(SearchManuallyButton.self)
    private var countsBody

    let action: () -> Void

    var body: some View {
        MacButton("Search manually", action: action)
            .countsLayout(countsBody)
    }
}
