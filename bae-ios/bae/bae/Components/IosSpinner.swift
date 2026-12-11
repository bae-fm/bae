import BaeKit
import BaeKitViews
import SwiftUI

/// A wait with no known length, as UIActivityIndicatorView draws it: the
/// system's spokes in secondary text, and the words of the wait beside it
/// when there are any. VoiceOver names the spokes by those words, or Loading
/// when there are none.
struct IosSpinner: View {
    @CountsBody(IosSpinner.self)
    private var countsBody

    private let label: Text?

    init(_ label: Text? = nil) {
        self.label = label
    }

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ProgressView()
                .progressViewStyle(.circular)
                .tint(Theme.textSecondary)
                .accessibilityLabel(label ?? Text("Loading"))
            if let label {
                label
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .countsLayout(countsBody)
    }
}
