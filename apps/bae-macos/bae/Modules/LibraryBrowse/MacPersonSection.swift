import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import SwiftUI

/// One section of a person's page: its heading with the count core gives,
/// over the first rows core says the page shows, with See all in the heading
/// when core says it offers it.
struct MacPersonSection: View {
    @CountsBody(MacPersonSection.self)
    private var countsBody

    let personId: String
    let personName: String
    let section: BridgePersonSection
    private let layout: MacPersonSectionRows.Layout?

    private let showAll: (PersonSeeAll, PersonSectionList?) -> Void
    @State
    private var list: PersonSectionList
    @State
    private var transferred = false

    init(
        personId: String,
        personName: String,
        section: BridgePersonSection,
        columns: Int,
        reads: PersonReads,
        onError: @escaping (any Error) -> Void,
        showAll: @escaping (PersonSeeAll, PersonSectionList?) -> Void
    ) {
        self.personId = personId
        self.personName = personName
        self.section = section
        self.showAll = showAll
        self.layout = MacPersonSectionRows.Layout(
            kind: section.kind,
            columns: columns > 0 ? columns : nil
        )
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
            personSectionReadNotice(for: list)
            if let layout {
                MacPersonSectionRows(
                    list: list,
                    previewPositions: Int(section.shown),
                    layout: layout
                )
            }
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
        MacSectionHeader(
            title: section.kind.title,
            count: section.count,
            onSeeAll: seeAllAction
        )
        .padding(.bottom, ThemeSpace.group)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
    }

    /// See all, when core says the heading offers it.
    private var seeAllAction: (() -> Void)? {
        guard section.showsSeeAll else { return nil }
        return {
            transferred = list.hasCount && list.initialLoadError == nil
            showAll(
                PersonSeeAll(
                    personId: personId,
                    personName: personName,
                    section: section.kind
                ),
                transferred ? list : nil
            )
        }
    }
}
