import BaeKit
import SwiftUI

/// One line of a Details row: words, and the page they open when the library
/// has one for them.
struct IosDetailsLine: Hashable {
    let text: String
    let link: LibraryRoute?
    /// Whether the line is the row's supporting line, such as a credit's role,
    /// in secondary text.
    let secondary: Bool

    init(_ text: String, link: LibraryRoute? = nil, secondary: Bool = false) {
        self.text = text
        self.link = link
        self.secondary = secondary
    }
}

/// One row of a Details section.
enum IosDetailsRow: Hashable {
    /// A fact of the release: its label at the start and its value at the end.
    case fact(label: String, value: String)
    /// A link to a page outside bae, such as a catalog's.
    case link(title: String, url: URL)
    /// Lines of words at the start, with `trailing` at the end, such as the
    /// tracks a credit covers, and `indent` levels in for a part of a work.
    case entry(lines: [IosDetailsLine], trailing: String?, indent: Int)
}

/// A heading over its rows.
struct IosDetailsSection: Hashable {
    let title: String
    let rows: [IosDetailsRow]
}

/// The sections of a Details page or a track's Credits, one under another,
/// each its heading over rows set apart by hairlines.
struct IosDetailsSections: View {
    private let sections: [IosDetailsSection]

    init(_ sections: [IosDetailsSection]) {
        self.sections = sections
    }

    var body: some View {
        ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
            VStack(alignment: .leading, spacing: 0) {
                IosListHeading(Text(verbatim: section.title))
                ForEach(Array(section.rows.enumerated()), id: \.offset) { _, row in
                    IosDetailsRowView(row: row)
                }
            }
        }
    }
}

/// A row, with a hairline above it.
private struct IosDetailsRowView: View {
    let row: IosDetailsRow

    @Environment(\.openLibraryRoute)
    private var open
    @Environment(\.openURL)
    private var openURL

    /// How far a level of a work's parts indents.
    private static var indentStep: CGFloat { 16 }

    var body: some View {
        content
            .themeText(.body)
            .padding(.vertical, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(maxWidth: .infinity, alignment: .leading)
            .overlay(alignment: .top) {
                Rectangle()
                    .fill(Theme.hairline)
                    .frame(height: ThemeSpace.hairline)
                    .padding(.horizontal, ThemeSpace.edge)
                    .accessibilityHidden(true)
            }
    }

    @ViewBuilder
    private var content: some View {
        switch row {
        case .fact(let label, let value):
            HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.group) {
                Text(verbatim: label)
                    .foregroundStyle(Theme.textSecondary)
                Spacer(minLength: 0)
                Text(verbatim: value)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.trailing)
            }
            .accessibilityElement(children: .combine)
        case .link(let title, let url):
            Button {
                openURL(url)
            } label: {
                Text(verbatim: title)
                    .foregroundStyle(Theme.textPrimary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(.isLink)
        case .entry(let lines, let trailing, let indent):
            HStack(alignment: .center, spacing: ThemeSpace.group) {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                        lineView(line)
                    }
                }
                Spacer(minLength: 0)
                if let trailing {
                    Text(verbatim: trailing)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textTertiary)
                        .multilineTextAlignment(.trailing)
                }
            }
            .padding(.leading, CGFloat(indent) * Self.indentStep)
            .accessibilityElement(children: .combine)
        }
    }

    @ViewBuilder
    private func lineView(_ line: IosDetailsLine) -> some View {
        let words = Text(verbatim: line.text)
            .themeText(line.secondary ? .detail : .body)
            .foregroundStyle(line.secondary ? Theme.textSecondary : Theme.textPrimary)
        if let link = line.link {
            Button {
                open(link)
            } label: {
                words.contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(.isLink)
        }
        else {
            words
        }
    }
}
