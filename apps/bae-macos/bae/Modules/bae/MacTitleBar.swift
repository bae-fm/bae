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

/// The room the bar leaves for the window's buttons, at their side.
private let titleBarButtonsRoom: CGFloat = 80
/// The bar's padding at its other side.
private let titleBarEdgePadding = ThemeSpace.edge

struct MacTitleBar: View {
    @CountsBody(MacTitleBar.self)
    private var countsBody

    /// The bar's height, which the search card below it is hung from.
    nonisolated static let height: CGFloat = 56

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
    /// Absent where no window controller hosts the bar, as in a shot, whose
    /// title bar runs from left to right.
    @Environment(TitleBarDirection.self)
    private var titleBarDirection: TitleBarDirection?
    @Environment(\.layoutDirection)
    private var layoutDirection
    /// Whether macOS puts the window's buttons at the bar's leading end: the
    /// title bar and bae's language can start from different sides.
    private var buttonsLead: Bool {
        (titleBarDirection?.layoutDirection ?? .leftToRight) == layoutDirection
    }
    private var leadingPadding: CGFloat {
        buttonsLead ? titleBarButtonsRoom : titleBarEdgePadding
    }
    private var trailingPadding: CGFloat {
        buttonsLead ? titleBarEdgePadding : titleBarButtonsRoom
    }
    /// Where the field is: the buttons, the gap and the bar's padding end
    /// the bar after it. Nil until the bar has measured both.
    private var measuredSearchFieldPlace: SearchFieldPlace? {
        guard trailingWidth > 0, searchFieldBox.height > 0 else { return nil }
        return SearchFieldPlace(
            field: TrailingRegion(
                trailingInset: trailingPadding + trailingWidth
                    + ThemeSpace.group,
                top: searchFieldBox.minY,
                width: searchFieldBox.width,
                height: searchFieldBox.height
            )
        )
    }

    var body: some View {
        ZStack {
            // Outside the padding below, so the tabs are in the window's
            // middle whichever side the buttons are at.
            MacSectionTabs(
                selection: uiStore.activeSection,
                onSelect: uiStore.switchSection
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
            .padding(.leading, leadingPadding)
            .padding(.trailing, trailingPadding)
        }
        .frame(height: Self.height)
        .background { WindowDragArea() }
        .background(alignment: .bottom) { MacDivider() }
        .onChange(of: measuredSearchFieldPlace, initial: true) { _, place in
            if let place { searchFieldPlace = place }
        }
        .readOnChange(of: searchText, initial: true) { _, newValue in
            libraryProjections.activateSearch(newValue)
        }
        // Blank text empties the search, which closes its card: a card left
        // open would show again as the next results arrive, also after the
        // field lost the keyboard.
        .onChange(of: libraryProjections.search.value, initial: true) {
            _,
            results in
            if results == nil { uiStore.showSearchPopover = false }
        }
        .onChange(of: libraryProjections.searchAnswersText) { _, answers in
            guard answers else { return }
            uiStore.showSearchAnswer(fieldHasKeyboard: searchFocused)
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
            if focused, libraryProjections.search.value != nil {
                uiStore.showSearchPopover = true
            }
        }
        .countsLayout(countsBody)
    }
}
