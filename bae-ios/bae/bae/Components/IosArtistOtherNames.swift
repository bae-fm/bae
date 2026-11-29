import BaeKit
import SwiftUI

/// The other names an artist's tracks credit them by, under the artist's
/// row: Also credited as, over the names joined by middle dots, in secondary
/// text.
struct IosArtistOtherNames: View {
    private let names: [String]

    init(_ names: [String]) {
        self.names = names
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("Also credited as")
                .foregroundStyle(Theme.textTertiary)
            Text(verbatim: names.joined(separator: " · "))
                .foregroundStyle(Theme.textSecondary)
        }
        .themeText(.detail)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.top, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.related)
        .accessibilityElement(children: .combine)
    }
}
