import BaeKit
import BaeKitViews
import MacComponents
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
        ReleaseListStack {
            MacPressingTable(kinds: kinds) {
                ForEach(groups) { group in
                    MacReleaseGroup(
                        group: group,
                        showsNarrowedOut: showsNarrowedOut,
                        isImporting: isImporting,
                        loadingPick: loadingPick,
                        releaseSelectionFailure: releaseSelectionFailure,
                        onRetryUnread: onRetryUnread,
                        onSelect: onSelect,
                    )
                }
            }
            trailing()
        }
        .padding(ThemeSpace.group)
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }
}

/// The list's parts down its leading edge, a group's gap apart. A part with no
/// height, such as the table of no releases, takes no gap.
private struct ReleaseListStack: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        arrange(width: proposal.width, subviews: subviews).size
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let tops = arrange(width: bounds.width, subviews: subviews).tops
        for (subview, top) in zip(subviews, tops) {
            subview.place(
                at: CGPoint(x: bounds.minX, y: bounds.minY + top),
                proposal: ProposedViewSize(width: bounds.width, height: nil)
            )
        }
    }

    /// The list's size, and where each part starts from its top.
    private func arrange(
        width: CGFloat?,
        subviews: Subviews
    ) -> (size: CGSize, tops: [CGFloat]) {
        let proposal = ProposedViewSize(width: width, height: nil)
        var size = CGSize.zero
        var tops: [CGFloat] = []
        for subview in subviews {
            let part = subview.sizeThatFits(proposal)
            if size.height > 0, part.height > 0 {
                size.height += ThemeSpace.group
            }
            tops.append(size.height)
            size.height += part.height
            size.width = max(size.width, part.width)
        }
        return (size, tops)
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
    /// The pick the person made that core is reading right now, if any.
    var loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    /// Identify the candidate again, reading once more the documents a run
    /// could not; `nil` where no run read any, as for a typed search.
    var onRetryUnread: (() -> Void)?
    let onSelect: (Pressing) -> Void

    /// A card all of whose rows were set aside shows only while they do.
    var body: some View {
        Group {
            if showsNarrowedOut || group.offersRows {
                MacReleaseCard(group: group)
                pressings
            }
        }
        .countsLayout(countsBody)
    }

    /// The group's pressing rows under the card, album by album, with the
    /// rows set aside after the offered ones, and under an album's rows the
    /// Discogs data notice where one of them is from Discogs. A section keeps
    /// its place while none of its rows shows, so the others keep their
    /// identity.
    private var pressings: some View {
        ForEach(Array(group.sections.enumerated()), id: \.offset) {
            _,
            section in
            if showsNarrowedOut || section.offersRows {
                if let album = section.album {
                    AlbumSectionHeading(album: album)
                }
                rows(of: section)
                if let page = section.discogsPage(
                    showsNarrowedOut: showsNarrowedOut
                ) {
                    MacDiscogsDataNotice(page: page)
                        .padding(.leading, Self.rowTextInset)
                }
            }
        }
    }

    private func rows(of section: PressingSection) -> some View {
        ForEach(
            showsNarrowedOut
                ? section.pressings + section.narrowedOut
                : section.pressings
        ) { pressing in
            MacPressingRow(
                pressing: pressing,
                isImporting: isImporting,
                isSelected: pressing.chosen,
                loading: loading(pressing),
                failure: releaseSelectionFailure,
                onRetryUnread: onRetryUnread,
                onSelect: onSelect,
            )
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
