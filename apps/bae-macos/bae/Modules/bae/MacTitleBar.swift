import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// View ▸ Search's requests to focus the window's search field. The
/// environment holds the object under its type.
public final class SearchFocusRequests: Observable {
    let publisher = PassthroughSubject<Void, Never>()

    public init() {}

    public func send() {
        publisher.send()
    }
}

/// The room the bar leaves for the window's buttons, at their side.
private let titleBarButtonsRoom: CGFloat = 80
/// The bar's padding at a side with no window buttons.
private let titleBarEdgePadding = ThemeSpace.edge
/// The width of the Activity button and the person's menu together, which the
/// search field leaves for them also while the Activity button is hidden.
private let titleBarControlsRoom = 2 * ThemeSize.hitTarget + ThemeSpace.group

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
    @Environment(SearchFocusRequests.self)
    private var searchFocusRequests
    @FocusState
    private var searchFocused: Bool
    /// Absent where no window controller hosts the bar, as in a shot, whose
    /// title bar runs from left to right.
    @Environment(TitleBarDirection.self)
    private var titleBarDirection: TitleBarDirection?
    @Environment(\.layoutDirection)
    private var layoutDirection
    /// The padding at the bar's trailing end. macOS puts the window's buttons
    /// at the side that the title bar starts from, which is this end where
    /// bae's language starts from the other side. Buttons at the leading end
    /// are in the part of the bar before the tabs, which has room for them.
    private var trailingPadding: CGFloat {
        let buttons = titleBarDirection?.layoutDirection ?? .leftToRight
        return buttons == layoutDirection
            ? titleBarEdgePadding : titleBarButtonsRoom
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
        // The parts before and after the tabs are as wide as each other, which
        // puts the tabs in the window's middle. The search field narrows where
        // its part is short of room.
        HStack(spacing: ThemeSpace.group) {
            Spacer(minLength: 0)
                .frame(maxWidth: .infinity)

            MacSectionTabs(
                selection: uiStore.activeSection,
                onSelect: uiStore.switchSection
            )

            HStack(spacing: ThemeSpace.group) {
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
                // Without an ideal width, the window's measure of the bar's
                // height, which proposes no width, also measures the field at
                // a width that the bar never shows.
                .frame(idealWidth: 300, maxWidth: 300)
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
            // The room of a hidden Activity button, so that the button's
            // coming and going leaves the field's width alone.
            .padding(.leading, max(0, titleBarControlsRoom - trailingWidth))
            .padding(.trailing, trailingPadding)
            .frame(maxWidth: .infinity, alignment: .trailing)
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
        .onReceive(searchFocusRequests.publisher) {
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
