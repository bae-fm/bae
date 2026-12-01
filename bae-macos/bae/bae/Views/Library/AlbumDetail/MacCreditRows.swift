import BaeKit
import SwiftUI

/// A section of an album's Details or of a track's Credits: its heading over
/// its rows.
struct MacCreditSection<Rows: View>: View {
    let title: LocalizedStringKey
    @ViewBuilder
    let rows: () -> Rows

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title)
                .themeText(.heading)
                .padding(.bottom, ThemeSpace.related)
            rows()
        }
        .accessibilityElement(children: .contain)
    }
}

/// The widths a credit row sets its name and role in. A track's Credits
/// popover is narrow: its rows have no column for tracks.
enum MacCreditColumns {
    static func name(narrow: Bool) -> CGFloat { narrow ? 190 : 160 }

    static func gap(narrow: Bool) -> CGFloat {
        narrow ? ThemeSpace.edge : ThemeSpace.group
    }
}

/// One row under a hairline: the name, the role beside it, and at the end
/// the tracks the credit covers.
struct MacCreditRow<Name: View, Role: View>: View {
    var narrow = false
    /// How many works the row's work is a part of: a part stands in from the
    /// work it belongs to.
    var depth = 0
    var tracks: String?
    @ViewBuilder
    let name: () -> Name
    @ViewBuilder
    let role: () -> Role

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacHairline()
            HStack(
                alignment: .firstTextBaseline,
                spacing: MacCreditColumns.gap(narrow: narrow)
            ) {
                name()
                    .padding(.leading, ThemeSpace.edge * CGFloat(depth))
                    .frame(
                        width: MacCreditColumns.name(narrow: narrow),
                        alignment: .leading
                    )
                role()
                    .foregroundStyle(Theme.textSecondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if let tracks {
                    Text(verbatim: tracks)
                        .foregroundStyle(Theme.textTertiary)
                        .lineLimit(1)
                        .fixedSize()
                }
            }
            .themeText(.body)
            .padding(.vertical, ThemeSpace.compact)
        }
        .accessibilityElement(children: .contain)
    }
}

/// One fact of a release under a hairline: its label, then its value.
struct MacFactRow<Value: View>: View {
    let label: LocalizedStringKey
    @ViewBuilder
    let value: () -> Value

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            MacHairline()
            HStack(
                alignment: .firstTextBaseline,
                spacing: MacCreditColumns.gap(narrow: false)
            ) {
                Text(label)
                    .foregroundStyle(Theme.textSecondary)
                    .frame(
                        width: MacCreditColumns.name(narrow: false),
                        alignment: .leading
                    )
                value()
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .themeText(.body)
            .padding(.vertical, ThemeSpace.compact)
        }
        .accessibilityElement(children: .contain)
    }
}

/// Text that opens a page or a file: in the colour of the text around it,
/// and underlined under the pointer.
struct MacLinkText: View {
    let text: String
    let action: () -> Void

    @State
    private var isHovering = false

    var body: some View {
        Button(action: action) {
            Text(verbatim: text)
                .underline(isHovering)
        }
        .buttonStyle(.plain)
        .onHover { isHovering = $0 }
    }
}

/// A name the library has a page for opens it, and any other name is plain
/// text.
struct MacNameText: View {
    let person: BridgeNameLink
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        if let link = person.link {
            MacLinkText(text: person.name) { onOpen(link) }
        }
        else {
            Text(verbatim: person.name)
        }
    }
}

/// The names of a row, joined as the viewer's language joins a list.
struct MacPeopleText: View {
    let people: [BridgeNameLink]
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        let separators = ListSeparators.between(people.count)
        FlowLayout(spacing: 0, rowSpacing: 0) {
            ForEach(Array(people.enumerated()), id: \.offset) { index, person in
                if index > 0 {
                    Text(verbatim: separators[index - 1])
                }
                MacNameText(person: person, onOpen: onOpen)
            }
        }
    }
}

enum ListSeparators {
    /// The text the viewer's list formatter puts between each two of `count`
    /// items, in order.
    static func between(_ count: Int) -> [String] {
        guard count > 1 else { return [] }
        let marks = (0..<count)
            .compactMap { index in
                Unicode.Scalar(0xE000 + index).map { String(Character($0)) }
            }
        guard marks.count == count else {
            return Array(repeating: ", ", count: count - 1)
        }
        var rest = Substring(ListFormatter.localizedString(byJoining: marks))
        var separators: [String] = []
        for mark in marks {
            guard let range = rest.range(of: mark) else {
                return Array(repeating: ", ", count: count - 1)
            }
            if mark != marks[0] {
                separators.append(String(rest[..<range.lowerBound]))
            }
            rest = rest[range.upperBound...]
        }
        return separators
    }
}

/// A credit row of Details or of a track's Credits.
struct MacDetailsCreditRow: View {
    let credit: BridgeDetailsCredit
    var narrow = false
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        MacCreditRow(narrow: narrow, tracks: credit.tracks.text) {
            MacPeopleText(people: credit.people, onOpen: onOpen)
        } role: {
            Text(verbatim: credit.role.text)
        }
    }
}

/// The Musicians or Production credits of Details or of a track's Credits,
/// left out when there are none.
struct MacCreditsSection: View {
    let title: LocalizedStringKey
    let credits: [BridgeDetailsCredit]
    var narrow = false
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        if !credits.isEmpty {
            MacCreditSection(title: title) {
                ForEach(Array(credits.enumerated()), id: \.offset) {
                    _,
                    credit in
                    MacDetailsCreditRow(
                        credit: credit,
                        narrow: narrow,
                        onOpen: onOpen
                    )
                }
            }
        }
    }
}
