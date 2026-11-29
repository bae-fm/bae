import BaeKit
import SwiftUI

/// One credit of an album: its role and its names.
struct IosAlbumCredit: Hashable {
    let role: String
    let names: String
}

/// An album's credits at the foot of its page: the Credits heading, then one
/// line per credit, its role in secondary text at the start and its names at
/// the end.
struct IosAlbumCredits: View {
    private let credits: [IosAlbumCredit]

    init(_ credits: [IosAlbumCredit]) {
        self.credits = credits
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            IosListHeading(Text("Credits"))
            ForEach(Array(credits.enumerated()), id: \.offset) { _, credit in
                HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.group) {
                    Text(verbatim: credit.role)
                        .foregroundStyle(Theme.textSecondary)
                    Spacer(minLength: 0)
                    Text(verbatim: credit.names)
                        .foregroundStyle(Theme.textPrimary)
                        .multilineTextAlignment(.trailing)
                }
                .themeText(.body)
                .padding(.vertical, ThemeSpace.related)
                .padding(.horizontal, ThemeSpace.edge)
                .accessibilityElement(children: .combine)
            }
        }
    }
}
