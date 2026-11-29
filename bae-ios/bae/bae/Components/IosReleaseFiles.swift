import BaeKit
import SwiftUI

/// One file of a release that no track plays from: its name and its kind.
struct IosReleaseFile: Hashable {
    let name: String
    let kind: String
}

/// The release's files that no track plays from, on the album page: the
/// Files heading, then a line per file, its name at the start and its kind
/// at the end, a hairline between lines.
struct IosReleaseFiles: View {
    private let files: [IosReleaseFile]

    init(_ files: [IosReleaseFile]) {
        self.files = files
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            IosListHeading(Text("Files"))
            ForEach(Array(files.enumerated()), id: \.offset) { index, file in
                HStack(spacing: ThemeSpace.group) {
                    Text(verbatim: file.name)
                        .foregroundStyle(Theme.textPrimary)
                        .lineLimit(1)
                        .truncationMode(.middle)
                    Spacer(minLength: 0)
                    Text(verbatim: file.kind)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                        .fixedSize()
                }
                .themeText(.body)
                .padding(.vertical, ThemeSpace.related)
                .padding(.horizontal, ThemeSpace.edge)
                .overlay(alignment: .top) {
                    Rectangle()
                        .fill(Theme.hairline)
                        .frame(height: ThemeSpace.hairline)
                        .padding(.leading, ThemeSpace.edge)
                        .opacity(index == 0 ? 0 : 1)
                        .accessibilityHidden(true)
                }
                .accessibilityElement(children: .combine)
            }
        }
    }
}
