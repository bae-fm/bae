import BaeKit
import BaeKitViews
import SwiftUI

/// A wait with no known length, as UIActivityIndicatorView draws it: the
/// system's spokes in secondary text, and the words of the wait beside it
/// when there are any. VoiceOver names the spokes by those words, or Loading
/// when there are none.
public struct IosSpinner: View, Equatable {
    @CountsBody(IosSpinner.self)
    private var countsBody

    private let label: Text?

    public init(_ label: Text? = nil) {
        self.label = label
    }

    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.label == rhs.label
    }

    public var body: some View {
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

extension IosSpinner {
    /// The spinner in the colours of a lightbox's dark stage, in both
    /// appearances.
    public func onStage() -> some View {
        environment(\.colorScheme, .dark)
    }
}
