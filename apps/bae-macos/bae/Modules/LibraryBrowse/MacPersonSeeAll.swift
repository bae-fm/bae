import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// A section of a person's page open to its whole list, in the page's place:
/// the section's name and the person's name over the same rows the section
/// shows. The list's count and rows come from core's reads of the section.
struct MacPersonSeeAll: View {
    @CountsBody(MacPersonSeeAll.self)
    private var countsBody

    let seeAll: PersonSeeAll
    /// The page's read of the person, which names them under the section's
    /// name once it has delivered.
    let headReader: PersonHeadReader
    /// Where the section's Discogs data notice opens over the whole list.
    let discogsPage: URL?

    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var list: PersonSectionList?
    /// How many tiles a row holds, once the list has a width. The width
    /// itself reaches no state, so a resize reruns the list only when it
    /// changes this count.
    @State
    private var columns: Int?

    init(
        seeAll: PersonSeeAll,
        headReader: PersonHeadReader,
        list: PersonSectionList?,
        columns: Int?,
        discogsPage: URL? = nil
    ) {
        self.seeAll = seeAll
        self.headReader = headReader
        self.discogsPage = discogsPage
        _list = State(initialValue: list)
        _columns = State(initialValue: columns)
    }

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: ThemeSpace.section) {
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    Text(seeAll.section.title)
                        .themeText(.title)
                    if let name = headReader.value?.name {
                        Text(name)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
                .id(PersonPagePlace.header)
                .keptRow(id: PersonPagePlace.header)
                if let list {
                    PersonSectionReadNotice(list: list, look: .centered)
                    MacPersonSectionRows(
                        list: list,
                        kind: seeAll.section,
                        preview: nil,
                        columns: columns,
                        seeAllDiscogsPage: discogsPage
                    )
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .onGeometryChange(for: Int?.self) {
                $0.size.width > 0
                    ? MacArtistAlbumGrid.columns(in: $0.size.width) : nil
            } action: {
                columns = $0
            }
        }
        .keepsTopRowOfLists()
        .readsPersonSection(
            $list,
            personId: seeAll.personId,
            kind: seeAll.section,
            reads: library.personReads,
            onError: { [uiStore] in uiStore.showError($0) }
        )
        .countsLayout(countsBody)
    }
}
