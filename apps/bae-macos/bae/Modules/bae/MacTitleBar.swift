import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import FormFields
import MacComponents
import MacServices
import SwiftUI

extension EnvironmentValues {
    /// View ▸ Search's requests to focus the window's search field.
    @Entry
    var searchFocusRequests = PassthroughSubject<Void, Never>()
}

private let titleBarLeadingPadding: CGFloat = 80
private let titleBarTrailingPadding = ThemeSpace.edge

struct MacTitleBar: View {
    @CountsBody(MacTitleBar.self)
    private var countsBody

    /// The bar's height, which the search card below it is hung from.
    static let height: CGFloat = 56

    @Environment(LibraryProjectionStore.self)
    private var libraryProjections
    @Environment(UiStore.self)
    var uiStore
    @Binding
    var searchText: String
    /// Where the search field is, measured from the bar's trailing edge,
    /// which the bar sets once it has measured it, so the search dropdown can
    /// hang under it. A change of the window's width does not change it.
    @Binding
    var searchFieldPlace: SearchFieldPlace?
    /// The field's top and size in the bar, measured when the bar lays out.
    @State
    private var searchFieldBox: CGRect = .zero
    /// The width of the activity and avatar buttons, which end the bar.
    @State
    private var trailingWidth: CGFloat = 0
    @Environment(\.searchFocusRequests)
    private var searchFocusRequests
    @FocusState
    private var searchFocused: Bool
    /// Where the field is: the buttons, the gap and the bar's padding end
    /// the bar after it. Nil until the bar has measured both.
    private var measuredSearchFieldPlace: SearchFieldPlace? {
        guard trailingWidth > 0, searchFieldBox.height > 0 else { return nil }
        return SearchFieldPlace(
            field: TrailingRegion(
                trailingInset: titleBarTrailingPadding + trailingWidth
                    + ThemeSpace.group,
                top: searchFieldBox.minY,
                width: searchFieldBox.width,
                height: searchFieldBox.height
            )
        )
    }

    var body: some View {
        ZStack {
            MacSectionTabs(
                selection: uiStore.activeSection,
                onSelect: uiStore.switchSection
            )
            .padding(
                .trailing,
                titleBarLeadingPadding - titleBarTrailingPadding
            )

            HStack(spacing: ThemeSpace.group) {
                Spacer()
                MacSearchField(
                    edits: TextEdits($searchText),
                    prompt: "Search",
                    focused: $searchFocused,
                    onEscape: {
                        searchFocused = false
                        uiStore.showSearchPopover = false
                    }
                )
                .equatable()
                .frame(width: 300)
                .onGeometryChange(for: CGRect.self) { geometry in
                    // The field's top and size, not its left: the left
                    // follows the window's width.
                    let frame = geometry.frame(
                        in: .named(SearchOverlaySpace.name)
                    )
                    return CGRect(
                        x: 0,
                        y: frame.minY,
                        width: frame.width,
                        height: frame.height
                    )
                } action: {
                    searchFieldBox = $0
                }

                HStack(spacing: ThemeSpace.group) {
                    MacActivityButton()

                    MacAvatarButton()
                }
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.width
                } action: {
                    trailingWidth = $0
                }
            }
        }
        .padding(.leading, titleBarLeadingPadding)
        .padding(.trailing, titleBarTrailingPadding)
        .frame(height: Self.height)
        .background { WindowDragArea() }
        .background(alignment: .bottom) { MacDivider() }
        .onChange(of: measuredSearchFieldPlace, initial: true) { _, place in
            if let place { searchFieldPlace = place }
        }
        .readOnChange(of: searchText, initial: true) { _, newValue in
            libraryProjections.activateSearch(newValue)
            if searchText.isEmpty {
                uiStore.showSearchPopover = false
                uiStore.searchResults = nil
            }
        }
        .onChange(of: libraryProjections.search.value) { _, results in
            guard let results else { return }
            // An answer for new text shows the card again, such as after a
            // turn of the wheel hid it, while the field has the keyboard: a
            // late answer must not put the card back over what a press
            // outside it opened. An answer for the same text comes when the
            // library changes, and leaves a hidden card hidden.
            let answersNewText = results.query != uiStore.searchResults?.query
            uiStore.searchResults = results
            if answersNewText, searchFocused {
                uiStore.showSearchPopover = true
            }
        }
        .onChange(of: libraryProjections.search.error?.line) { _, line in
            guard let line else { return }
            uiStore.showError(String(localized: "Search failed: \(line)"))
        }
        .onDisappear {
            libraryProjections.deactivateSearch()
        }
        .onReceive(searchFocusRequests) {
            searchFocused = true
        }
        // Refocusing the field reopens a dropdown that was dismissed (Escape,
        // click-away) while a query and its results are still present.
        .onChange(of: searchFocused) { _, focused in
            if focused, !searchText.isEmpty, uiStore.searchResults != nil {
                uiStore.showSearchPopover = true
            }
        }
        .countsLayout(countsBody)
    }
}
