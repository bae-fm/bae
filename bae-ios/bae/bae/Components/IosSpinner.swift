import BaeKit
import SwiftUI

/// A wait with no known length, as UIActivityIndicatorView draws it: the
/// system's spokes in secondary text, and the words of the wait beside it
/// when there are any.
struct IosSpinner: View {
    private let label: Text?

    init(_ label: Text? = nil) {
        self.label = label
    }

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ProgressView()
                .progressViewStyle(.circular)
                .tint(Theme.textSecondary)
            if let label {
                label
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
    }
}
