import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A section of an album's Details or of a track's Credits: its heading over
/// its rows.
public struct MacCreditSection<Rows: View>: View {
    @CountsBody(MacCreditSection.self)
    private var countsBody

    let title: LocalizedStringKey
    @ViewBuilder
    let rows: () -> Rows

    public init(
        title: LocalizedStringKey,
        @ViewBuilder rows: @escaping () -> Rows
    ) {
        self.title = title
        self.rows = rows
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title)
                .themeText(.heading)
                .padding(.bottom, ThemeSpace.related)
            rows()
        }
        // VoiceOver reads the section as a group named by its heading.
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text(title))
        .countsLayout(countsBody)
    }
}

extension BridgeCreditsSection {
    /// The heading over the section's rows.
    public var heading: LocalizedStringKey {
        switch self {
        case .musicians: "Musicians"
        case .works(let heading, _): heading == .work ? "Work" : "Works"
        case .production: "Production"
        case .other: "Other"
        }
    }
}

/// A credit row of Details or of a track's Credits.
struct MacDetailsCreditRow: View {
    @CountsBody(MacDetailsCreditRow.self)
    private var countsBody

    let credit: BridgeDetailsCredit
    var narrow = false
    var pointerOver: String?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        MacCreditRow(narrow: narrow, tracks: credit.tracks?.text) {
            MacPeopleText(
                people: credit.people,
                pointerOver: pointerOver,
                onOpen: onOpen
            )
        } role: {
            Text(verbatim: credit.role.text)
        }
        .countsLayout(countsBody)
    }
}

/// The credit and work sections core gave, each under its heading.
struct MacCreditSections: View {
    @CountsBody(MacCreditSections.self)
    private var countsBody

    let sections: [BridgeCreditsSection]
    var narrow = false
    /// The name or work title drawn as under the pointer.
    var pointerOver: String?
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (String) -> Void

    var body: some View {
        ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
            MacCreditSection(title: section.heading) {
                switch section {
                case .musicians(let credits), .production(let credits),
                    .other(let credits):
                    ForEach(Array(credits.enumerated()), id: \.offset) {
                        _,
                        credit in
                        MacDetailsCreditRow(
                            credit: credit,
                            narrow: narrow,
                            pointerOver: pointerOver,
                            onOpen: onOpen
                        )
                    }
                case .works(_, let works):
                    ForEach(works, id: \.workId) { work in
                        workRow(work)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func workRow(_ work: BridgeDetailsWork) -> some View {
        MacCreditRow(
            narrow: narrow,
            depth: Int(work.depth),
            tracks: work.tracks?.text
        ) {
            MacLinkText(
                text: work.title,
                drawsHover: pointerOver == work.title
            ) { onOpenWork(work.pageWorkId) }
        } role: {
            if let composers = work.composers {
                // The role column's grey, like the words between the writers.
                MacPeopleText(
                    people: composers.people,
                    wordColor: Theme.textSecondary,
                    linkColor: Theme.textSecondary,
                    pointerOver: pointerOver,
                    onOpen: onOpen
                )
            }
        }
    }
}
