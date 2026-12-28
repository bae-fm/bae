import BaeKit
import BaeKitViews
import SwiftUI

/// A heading over a run of rows in a plain list, such as Albums on an
/// artist's page. `lead` sets it in to the covers' edge, over rows that lead
/// with a column. `quiet` draws it in secondary text at the footnote's size,
/// for a count over the list. `count` follows the title in tertiary text:
/// how many rows the section lists, on a person's page. `inLibrary`, how many
/// of them the library holds, follows the count when the section also lists
/// some the library lacks. `seeAll` draws See all at the heading's end for a
/// section that lists more than it shows, and runs when it is pressed.
/// `pinned` fills the heading with the screen's background, for a heading the
/// list holds under the bar while its rows scroll beneath it.
public struct IosListHeading: View {
    @CountsBody(IosListHeading.self)
    private var countsBody
    @Environment(\.pixelLength)
    private var pixelLength

    private let title: Text
    private let isLead: Bool
    private let isQuiet: Bool
    private let isPinned: Bool
    private let count: Int?
    private let inLibrary: Int?
    private let seeAll: (() -> Void)?

    public init(
        _ title: Text,
        lead: Bool = false,
        quiet: Bool = false,
        pinned: Bool = false,
        count: Int? = nil,
        inLibrary: Int? = nil,
        seeAll: (() -> Void)? = nil
    ) {
        self.title = title
        self.isLead = lead
        self.isQuiet = quiet
        self.isPinned = pinned
        self.count = count
        self.inLibrary = inLibrary
        self.seeAll = seeAll
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.inline) {
            headline
            Spacer(minLength: ThemeSpace.related)
            if let seeAll {
                Button(action: seeAll) {
                    Text("See all")
                        .themeText(.detail)
                        .foregroundStyle(Theme.accent)
                        // The press area reaches past the label, which keeps
                        // the board's heading height: the area takes no layout.
                        .contentShape(.rect.inset(by: -ThemeSpace.compact))
                }
                .buttonStyle(.plain)
            }
        }
        .padding(.top, isQuiet ? ThemeSpace.related : ThemeSpace.section)
        // The board adds one display pixel to the regular heading line.
        .padding(.bottom, ThemeSpace.compact + (isQuiet ? 0 : pixelLength))
        .padding(.leading, leading)
        .padding(.trailing, ThemeSpace.edge)
        .background(isPinned ? AnyShapeStyle(Theme.background) : AnyShapeStyle(.clear))
        .countsLayout(countsBody)
    }

    private var headline: some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.related) {
            title
                .themeText(isQuiet ? .detail : .heading)
                .foregroundStyle(isQuiet ? Theme.textSecondary : Theme.textPrimary)
            if let count {
                Text.sectionCount(count, held: inLibrary)
                    .themeText(.body)
                    .foregroundStyle(Theme.textTertiary)
            }
        }
        .multilineTextAlignment(.leading)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }

    private var leading: CGFloat {
        isLead
            ? ThemeSpace.edge + IosTrackRow.timeColumn + ThemeSpace.group
            : ThemeSpace.edge
    }
}
