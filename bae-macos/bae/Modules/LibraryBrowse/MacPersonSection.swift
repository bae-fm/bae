import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacServices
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
    /// How many tiles a row holds.
    let columns: Int

    @Environment(Library.self)
    private var library
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var list: PersonSectionList?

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

    @ViewBuilder
    private var rows: some View {
        // A stack, which is a view while it has no rows: the read below
        // starts from it, and a conditional with nothing in it would not.
        VStack(spacing: 0) {
            if let list,
                section.kind.isWorks || section.kind.isMembers
                    || columns > 0
            {
                MacPersonSectionRows(
                    list: list,
                    limit: Int(section.shown),
                    columns: columns
                )
            }
        }
        .padding(.bottom, ThemeSpace.section)
        .readsPersonSection(
            $list,
            personId: personId,
            kind: section.kind,
            reads: library.personReads,
            onError: { [uiStore] in uiStore.showError($0) }
        )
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
            session.openSeeAll(
                PersonSeeAll(
                    personId: personId,
                    personName: personName,
                    section: section.kind
                )
            )
        }
    }
}
