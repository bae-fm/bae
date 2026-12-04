import BaeKit
import SwiftUI

/// A section of a person's page open to its whole list, in the page's place:
/// the section's name and the person's name over the same rows the section
/// shows. The list's count and rows come from core's reads of the section.
struct MacPersonSeeAll: View {
    let seeAll: PersonSeeAll

    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var list: PersonSectionList?
    @State
    private var width: CGFloat = 0

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: ThemeSpace.section) {
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    Text(seeAll.section.title)
                        .themeText(.title)
                    Text(seeAll.personName)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
                if let list,
                    seeAll.section.isWorks || seeAll.section.isMembers
                        || width > 0
                {
                    MacPersonSectionRows(
                        list: list,
                        limit: nil,
                        columns: MacArtistAlbumGrid.columns(in: width)
                    )
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.width
            } action: {
                width = $0
            }
        }
        .readsPersonSection(
            $list,
            personId: seeAll.personId,
            kind: seeAll.section,
            reads: library.personReads,
            onError: { [uiStore] in uiStore.showError($0) }
        )
    }
}
