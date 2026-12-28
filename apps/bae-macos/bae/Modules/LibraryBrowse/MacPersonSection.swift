import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import SwiftUI

/// One section of a person's page: its heading with the counts core gives,
/// over the first rows core says the page shows, with See all in the heading
/// when core says it offers it.
struct MacPersonSection: View {
    @CountsBody(MacPersonSection.self)
    private var countsBody

    let personId: String
    let section: BridgeListedSection
    private let columns: Int?

    private let showAll: (PersonSeeAll, PersonSectionList?) -> Void
    @State
    private var list: PersonSectionList
    @State
    private var transferred = false

    init(
        personId: String,
        section: BridgeListedSection,
        columns: Int,
        reads: PersonReads,
        onError: @escaping (any Error) -> Void,
        showAll: @escaping (PersonSeeAll, PersonSectionList?) -> Void
    ) {
        self.personId = personId
        self.section = section
        self.showAll = showAll
        self.columns = columns > 0 ? columns : nil
        _list = State(
            initialValue: PersonSectionList(
                reads: reads,
                personId: personId,
                kind: section.kind,
                onError: onError
            )
        )
    }

    /// A `Section`, so the page's lazy column pins the heading at the top
    /// of the card while the section's rows scroll under it.
    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        Section {
            rows
        } header: {
            header
        }
    }

    private var rows: some View {
        VStack(spacing: 0) {
            // Where the rows start, under the heading. While the heading is
            // at the top of the screen, the page keeps this place, so that a
            // row that arrives first in the section shows under the heading.
            PersonPagePlace.sectionStart(section.kind).mark
            PersonSectionReadNotice(list: list, look: .filled)
            MacPersonSectionRows(
                list: list,
                kind: section.kind,
                preview: section,
                columns: columns
            )
        }
        .padding(.bottom, ThemeSpace.section)
        .readTaskOnAppearance(id: section.kind) {
            guard !Task.isCancelled else { return }
            transferred = false
            list.startInitialLoad()
        }
        .onDisappear {
            if !transferred { list.cancel() }
        }
    }

    private var header: some View {
        MacListHeading(
            title: section.kind.title,
            count: section.count,
            held: section.held,
            onSeeAll: seeAllAction
        )
        .padding(.bottom, ThemeSpace.group)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
        // A pinned heading stands a section gap under the card's top edge,
        // and this covers the rows that scroll through that gap. Unpinned,
        // it covers the gap that every heading follows.
        .background(alignment: .top) {
            Rectangle()
                .fill(Theme.surface)
                .frame(height: ThemeSpace.section)
                .offset(y: -ThemeSpace.section)
        }
    }

    /// See all, when core says the heading offers it.
    private var seeAllAction: (() -> Void)? {
        guard section.showsSeeAll else { return nil }
        return {
            transferred = list.hasLiveCount
            showAll(
                PersonSeeAll(personId: personId, section: section.kind),
                transferred ? list : nil
            )
        }
    }
}
