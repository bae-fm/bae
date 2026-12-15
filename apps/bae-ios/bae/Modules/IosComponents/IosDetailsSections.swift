import BaeKit
import BaeKitViews
import IosServices
import SwiftUI

/// One line of a Details row: words, and the page they open when the library
/// has one for them.
public struct IosDetailsLine: Hashable {
    let text: String
    let link: LibraryRoute?
    /// Whether the line is the row's supporting line, such as a credit's role,
    /// in secondary text.
    let secondary: Bool

    public init(_ text: String, link: LibraryRoute? = nil, secondary: Bool = false) {
        self.text = text
        self.link = link
        self.secondary = secondary
    }
}

/// One row of a credits section: lines of words at the start, with `trailing`
/// at the end, such as the tracks a credit covers, and `indent` levels in for
/// a part of a work.
public struct IosDetailsRow: Hashable {
    let lines: [IosDetailsLine]
    let trailing: String?
    let indent: Int

    public init(
        lines: [IosDetailsLine],
        trailing: String?,
        indent: Int
    ) {
        self.lines = lines
        self.trailing = trailing
        self.indent = indent
    }
}

/// A heading over its rows.
public struct IosDetailsSection: Hashable {
    let title: String
    let rows: [IosDetailsRow]

    public init(
        title: String,
        rows: [IosDetailsRow]
    ) {
        self.title = title
        self.rows = rows
    }
}

/// The sections of a track's Credits, one under another,
/// each its heading over its rows.
struct IosDetailsSections: View {
    @CountsBody(IosDetailsSections.self)
    private var countsBody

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
            // The board's region: the heading and the rows under one label.
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Text(verbatim: section.title))
        }
        .countsLayout(countsBody)
    }
}

/// A row.
private struct IosDetailsRowView: View {
    @CountsBody(IosDetailsRowView.self)
    private var countsBody

    let row: IosDetailsRow

    /// How far a level of a work's parts indents.
    private static var indentStep: CGFloat { 16 }

    var body: some View {
        content
            .padding(.vertical, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(maxWidth: .infinity, alignment: .leading)
            .countsLayout(countsBody)
    }

    private var content: some View {
        HStack(alignment: .center, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(Array(row.lines.enumerated()), id: \.offset) { _, line in
                    lineView(line)
                }
            }
            Spacer(minLength: 0)
            if let trailing = row.trailing {
                Text(verbatim: trailing)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
                    .multilineTextAlignment(.trailing)
            }
        }
        .padding(.leading, CGFloat(row.indent) * Self.indentStep)
    }

    private func lineView(_ line: IosDetailsLine) -> some View {
        IosDetailsLineView(
            line: line,
            text: line.secondary ? .detail : .body,
            color: line.secondary ? Theme.textSecondary : Theme.textPrimary
        )
    }
}

/// One line of words, which opens the page its `link` names when it has one.
struct IosDetailsLineView: View {
    @CountsBody(IosDetailsLineView.self)
    private var countsBody

    let line: IosDetailsLine
    let text: ThemeText
    let color: Color

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        let words = Text(verbatim: line.text)
            .themeText(text)
            .foregroundStyle(color)
        Group {
            if let link = line.link {
                Button {
                    open(link)
                } label: {
                    words.contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityRemoveTraits(.isButton)
                .accessibilityAddTraits(.isLink)
            }
            else {
                words
            }
        }
        .countsLayout(countsBody)
    }
}
