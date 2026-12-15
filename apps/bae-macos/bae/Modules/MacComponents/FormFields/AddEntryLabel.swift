import BaeKit
import BaeKitViews
import SwiftUI

/// The words every list of the release editor adds an entry with: a plus and
/// the words, in the accent.
public struct AddEntryLabel: View {
    @CountsBody(AddEntryLabel.self)
    private var countsBody

    let words: String

    public init(
        words: String
    ) {
        self.words = words
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.line) {
            Image(systemName: "plus")
                .themeIcon(.small)
            Text(verbatim: words)
                .themeText(.body)
        }
        .foregroundStyle(Theme.accent)
        .countsLayout(countsBody)
    }
}
