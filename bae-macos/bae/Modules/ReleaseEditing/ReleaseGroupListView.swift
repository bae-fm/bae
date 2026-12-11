import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// A scrolling table of the release groups' pressings, closed by `trailing`
/// inside the scroll so it scrolls with the results. A typed search's table
/// has no identifier columns.
struct ReleaseGroupListView<Trailing: View>: View {
    @CountsBody(ReleaseGroupListView.self)
    private var countsBody

    let groups: [ReleaseGroup]
    let isImporting: Bool
    /// What the candidate's own text agrees with about each release, keyed by
    /// release id; empty for typed-search results.
    var agreements: [String: BridgeAgreements] = [:]
    /// The pick the person made that core is reading, if any.
    let loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    let onSelect: (Pressing) -> Void
    @ViewBuilder
    let trailing: () -> Trailing

    var body: some View {
        ScrollView {
            ReleaseGroupListContent(
                groups: groups,
                isImporting: isImporting,
                agreements: agreements,
                loadingPick: loadingPick,
                releaseSelectionFailure: releaseSelectionFailure,
                onSelect: onSelect,
                trailing: trailing,
            )
        }
        .countsLayout(countsBody)
    }
}

/// The list itself, for a scroll that holds more than the list — the ledger
/// above it in the AUTOMATIC section.
struct ReleaseGroupListContent<Trailing: View>: View {
    @CountsBody(ReleaseGroupListContent.self)
    private var countsBody

    let groups: [ReleaseGroup]
    /// Whether the rows a run's agreement set aside show on their cards.
    var showsNarrowedOut = false
    let isImporting: Bool
    var agreements: [String: BridgeAgreements] = [:]
    /// The identifier kinds the run found, which head the table's columns;
    /// none for typed-search results.
    var kinds: [PressingKind] = []
    let loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    /// Identify the candidate again, reading once more the documents a run
    /// could not; `nil` where no run read any, as for a typed search.
    var onRetryUnread: (() -> Void)?
    let onSelect: (Pressing) -> Void
    @ViewBuilder
    let trailing: () -> Trailing

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            MacPressingTable(kinds: kinds) {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    ForEach(groups) { group in
                        MacReleaseGroup(
                            group: group,
                            showsNarrowedOut: showsNarrowedOut,
                            isImporting: isImporting,
                            agreements: agreements,
                            loadingPick: loadingPick,
                            releaseSelectionFailure: releaseSelectionFailure,
                            onRetryUnread: onRetryUnread,
                            onSelect: onSelect,
                        )
                    }
                }
            }
            trailing()
        }
        .padding(ThemeSpace.group)
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }
}

/// The album a section of a card's rows are pressings of: its own title, and
/// its catalog's name opening its page there.
struct AlbumSectionHeading: View {
    @CountsBody(AlbumSectionHeading.self)
    private var countsBody

    let album: BridgeAlbumHeading

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            Text(album.title)
                .themeText(.strong)
                .cutLine(.prose)
            AlbumSourceLink(source: album.source)
        }
        .padding(.top, ThemeSpace.related)
        .padding(.bottom, ThemeSpace.line)
        .padding(.leading, ThemeSpace.related)
        .countsLayout(countsBody)
    }
}

/// A line of words under a found pressing's row, set in to where the row's
/// text starts: why the release was not picked, or what a source left out.
struct MacPressingNote: View {
    @CountsBody(MacPressingNote.self)
    private var countsBody

    let text: String
    /// Whether the note says why the release found was not picked, in the
    /// warning colour; without it the note is tertiary.
    var warning = false

    var body: some View {
        Text(text)
            .themeText(.detail)
            .foregroundStyle(warning ? Theme.warning : Theme.textTertiary)
            .padding(.leading, MacReleaseGroup.rowTextInset)
            .countsLayout(countsBody)
    }
}

/// One release group: its card with the pressing rows beneath, on the table's
/// grid.
struct MacReleaseGroup: View {
    @CountsBody(MacReleaseGroup.self)
    private var countsBody

    /// Where a pressing row's text starts, from the group's leading edge.
    static let rowTextInset = MacPressingRow.horizontalPadding

    let group: ReleaseGroup
    /// Whether the rows a run's agreement set aside show beneath the offered
    /// ones.
    var showsNarrowedOut = false
    let isImporting: Bool
    var agreements: [String: BridgeAgreements] = [:]
    /// The pick the person made that core is reading right now, if any.
    var loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    /// Identify the candidate again, reading once more the documents a run
    /// could not; `nil` where no run read any, as for a typed search.
    var onRetryUnread: (() -> Void)?
    let onSelect: (Pressing) -> Void

    /// Each section's rows as shown: the offered ones, then the ones set
    /// aside while those show.
    var shownSections: [(album: BridgeAlbumHeading?, rows: [Pressing])] {
        group.sections.map { section in
            (
                section.album,
                showsNarrowedOut
                    ? section.pressings + section.narrowedOut
                    : section.pressings
            )
        }
    }

    /// A card all of whose rows were set aside shows only while they do.
    var body: some View {
        Group {
            let sections = shownSections
            if sections.contains(where: { !$0.rows.isEmpty }) {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    MacReleaseCard(group: group)
                    pressings(sections)
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// The group's pressing rows under the card, album by album, with the
    /// rows set aside after the offered ones.
    private func pressings(
        _ sections: [(album: BridgeAlbumHeading?, rows: [Pressing])]
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            ForEach(Array(sections.enumerated()), id: \.offset) {
                _,
                section in
                if let album = section.album, !section.rows.isEmpty {
                    AlbumSectionHeading(album: album)
                }
                ForEach(section.rows) { pressing in
                    MacPressingRow(
                        pressing: pressing,
                        isImporting: isImporting,
                        agreements: agreements[pressing.id],
                        isSelected: pressing.chosen,
                        loading: loading(pressing),
                        failure: releaseSelectionFailure,
                        onRetryUnread: onRetryUnread,
                        onSelect: onSelect,
                    )
                }
            }
        }
    }

    /// How core reads a pick on this row right now. When the person picked
    /// this row and core is still reading it, returns `.followed` with the
    /// apply that holds the step core's read is at. When core reads no pick
    /// of the person's, returns `.unattended` if core says this row holds the
    /// release that identification picked on its own and core is reading.
    func loading(_ pressing: Pressing) -> PickReading? {
        if let loadingPick {
            return loadingPick.pressing == pressing.link.record
                ? .followed(loadingPick.apply) : nil
        }
        return pressing.pickBeingRead ? .unattended : nil
    }
}
