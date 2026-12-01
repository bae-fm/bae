import BaeKit
import SwiftUI

/// The album's Details page below its bar, which the Details button of the
/// album page's head opens: the album's title with its artist under it, then
/// the release's sections (`sections`) one under another, as core ordered
/// them.
struct IosReleaseDetails: View {
    private let title: String
    private let artist: String
    private let sections: [IosDetailsSection]

    init(title: String, artist: String, sections: [IosDetailsSection]) {
        self.title = title
        self.artist = artist
        self.sections = sections
    }

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                    .accessibilityAddTraits(.isHeader)
                Text(verbatim: artist)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.top, ThemeSpace.related)
            IosDetailsSections(sections)
        }
        .padding(.bottom, ThemeSpace.section)
    }
}
