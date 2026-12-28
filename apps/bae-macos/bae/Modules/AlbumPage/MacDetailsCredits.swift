import AlbumTracks
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The credits of the Details sheet: the musicians as tiles, then the works,
/// production and other credits as rows on one grid, each section under its
/// heading, in the order core gave them. A name, work or writer that opens a
/// page draws in the accent; roles, instruments and tracks are grey.
struct MacDetailsCredits: View {
    @CountsBody(MacDetailsCredits.self)
    private var countsBody

    let sections: [BridgeCreditsSection]
    let pointerOver: String?
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (BridgeWorkPage) -> Void

    /// The grid's first two columns, which every section shares so its roles,
    /// names and tracks line up from section to section.
    private static let roleWidth: CGFloat = 160
    private static let nameWidth: CGFloat = 240

    var body: some View {
        ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
            MacCreditSection(title: section.heading) {
                switch section {
                case .musicians(let credits): tiles(credits)
                case .works(_, let works): workRows(works)
                case .production(let credits), .other(let credits):
                    rows(credits)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityLabel(section.heading)
        }
        .countsLayout(countsBody)
    }

    /// A tile for each musician: a round picture, the name, what they played
    /// and, when the credit covers only some tracks, which.
    private func tiles(_ credits: [BridgeDetailsCredit]) -> some View {
        FlowLayout(spacing: ThemeSpace.section, rowSpacing: ThemeSpace.group) {
            ForEach(Array(credits.enumerated()), id: \.offset) { _, credit in
                ForEach(Array(credit.people.enumerated()), id: \.offset) {
                    _,
                    person in
                    tile(person, credit)
                }
            }
        }
    }

    private func tile(_ person: BridgeNameLink, _ credit: BridgeDetailsCredit)
        -> some View
    {
        HStack(spacing: ThemeSpace.related) {
            Artwork(
                imageRef: person.picture,
                pointSize: 56,
                cornerRadius: 28
            )
            .frame(width: 56, height: 56)
            VStack(alignment: .leading, spacing: 0) {
                MacNameText(
                    person: person,
                    linkTint: Theme.accent,
                    drawsHover: pointerOver == person.name,
                    onOpen: onOpen
                )
                .themeText(.body)
                Text(verbatim: credit.role.text)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                if let tracks = credit.tracks {
                    Text(verbatim: tracks.text)
                        .themeText(.fine)
                        .foregroundStyle(Theme.textTertiary)
                }
            }
        }
    }

    private func rows(_ credits: [BridgeDetailsCredit]) -> some View {
        grid {
            ForEach(Array(credits.enumerated()), id: \.offset) { _, credit in
                GridRow {
                    Text(verbatim: credit.role.text)
                        .foregroundStyle(Theme.textSecondary)
                        .frame(width: Self.roleWidth, alignment: .leading)
                    MacPeopleText(
                        people: credit.people,
                        linkColor: Theme.accent,
                        pointerOver: pointerOver,
                        onOpen: onOpen
                    )
                    .frame(width: Self.nameWidth, alignment: .leading)
                    tracks(credit.tracks)
                }
            }
        }
    }

    /// Each work with "by" and its writers, then its tracks; a part stands in
    /// under the work it belongs to.
    private func workRows(_ works: [BridgeDetailsWork]) -> some View {
        grid {
            ForEach(works, id: \.workId) { work in
                GridRow {
                    MacLinkText(
                        text: work.title,
                        tint: Theme.accent,
                        drawsHover: pointerOver == work.title
                    ) {
                        onOpenWork(work.page)
                    }
                    .padding(.leading, ThemeSpace.edge * CGFloat(work.depth))
                    .frame(width: Self.roleWidth, alignment: .leading)
                    writers(work.composers)
                        .frame(width: Self.nameWidth, alignment: .leading)
                    tracks(work.tracks)
                }
            }
        }
    }

    @ViewBuilder
    private func writers(_ composers: BridgePeopleLine?) -> some View {
        if let composers {
            MacPeopleText(
                people: composers.people,
                lead: String(localized: "by"),
                // "by" and the words between writers are grey.
                wordColor: Theme.textSecondary,
                linkColor: Theme.accent,
                pointerOver: pointerOver,
                onOpen: onOpen
            )
        }
        else {
            Color.clear.frame(width: 0, height: 0)
        }
    }

    @ViewBuilder
    private func tracks(_ covered: BridgeCoveredTracks?) -> some View {
        if let covered {
            Text(verbatim: covered.text)
                .foregroundStyle(Theme.textTertiary)
                .lineLimit(1)
                .fixedSize()
        }
        else {
            Color.clear.frame(width: 0, height: 0)
        }
    }

    private func grid<Rows: View>(@ViewBuilder _ rows: () -> Rows)
        -> some View
    {
        Grid(
            alignment: .leading,
            horizontalSpacing: ThemeSpace.page,
            verticalSpacing: ThemeSpace.row * 2
        ) {
            rows()
        }
        .padding(.vertical, ThemeSpace.row)
        .themeText(.body)
    }
}
