import BaeKit
import BaeKitViews
import SwiftUI

/// A library screen on an iPhone: the bar with its actions (`trailing`: the
/// Activity button, More and the person's picture); the view's name as the
/// large title, which opens the menu that picks the view (`viewMenu`); the
/// search field under it; the content; and the mini player over the foot
/// (`nowPlaying`). Once the content scrolls under the bar, the title moves
/// into the bar and the search field scrolls away. A tap on the search field
/// opens Search (`search`): the field, with what the person types, and
/// Cancel take the bar's place, and the title leaves; Cancel clears the
/// text and closes Search. Content that fills what is
/// left of the screen, such as a notice centred in it, takes
/// `iosFillsScreen()`.
public struct IosLibraryScreen<
    Trailing: View,
    ViewMenu: View,
    Content: View,
    NowPlaying: View
>: View {
    @CountsBody(IosLibraryScreen.self)
    private var countsBody

    private let title: Text
    private let trailing: Trailing
    private let viewMenu: ViewMenu
    /// The content, which the screen builds in its geometry reader's
    /// closure. SwiftUI runs that closure apart from the screen's body, so
    /// what the content reads, such as Search's text, runs the closure alone.
    private let content: () -> Content
    private let nowPlaying: NowPlaying
    /// Search, which the screen reads whether it is open from and the
    /// search bar reads the text from. The screen takes the object, not
    /// bindings to its values: SwiftUI updates a view's bindings in each
    /// update of the window while the screen appears and runs the body
    /// again for each, though nothing the screen shows changed.
    private let search: IosLibrarySearch
    /// Whether the content stays at its top while it is there, so that rows
    /// that come above the first one show.
    private let staysAtTop: Bool

    /// Whether the content scrolled the large title under the bar.
    @State
    private var isCollapsed = false
    /// The height of the title and the search field over the content,
    /// which only the scroll's collapse reads, so that its changes run no
    /// body of the screen.
    @State
    private var headerHeight = IosMeasuredHeight()

    /// The bar's height, as UIKit's navigation bar draws it.
    private static var barHeight: CGFloat { 44 }

    public init(
        _ title: Text,
        search: IosLibrarySearch,
        staysAtTop: Bool,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder viewMenu: () -> ViewMenu,
        @ViewBuilder content: @escaping () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.title = title
        self.search = search
        self.staysAtTop = staysAtTop
        self.trailing = trailing()
        self.viewMenu = viewMenu()
        self.content = content
        self.nowPlaying = nowPlaying()
    }

    public var body: some View {
        VStack(spacing: 0) {
            if search.isOpen {
                IosLibrarySearchBar(search: search)
            }
            else {
                bar
            }
            GeometryReader { _ in
                ScrollView {
                    iosScreenColumn {
                        header
                            .onGeometryChange(for: CGFloat.self) {
                                $0.size.height
                            } action: { [headerHeight] in
                                headerHeight.value = $0
                            }
                        content()
                            .frame(maxWidth: .infinity, alignment: .top)
                    }
                }
                // Never collapsed before the header has measured itself: the
                // content starts at its top, so the answer is false until the
                // first scroll, which reads the measured height.
                .onScrollGeometryChange(for: Bool.self) { [headerHeight] geometry in
                    !search.isOpen && headerHeight.value > 0
                        && geometry.contentOffset.y + geometry.contentInsets.top
                            > headerHeight.value - IosSearchField.height
                } action: { _, collapsed in
                    isCollapsed = collapsed
                }
                .keepsTopRowOfLists(staysAtTop: staysAtTop)
            }
        }
        .iosMiniPlayerInset {
            nowPlaying
        }
        .foregroundStyle(Theme.textPrimary)
        .background(Theme.background)
        .toolbar(.hidden, for: .navigationBar)
        .countsLayout(countsBody)
    }

    /// The collapsed title comes before the actions in the bar, so VoiceOver
    /// reads it first, as the board does.
    private var bar: some View {
        ZStack {
            if isCollapsed {
                titleMenu(large: false)
                    .accessibilitySortPriority(1)
            }
            HStack(spacing: ThemeSpace.group) {
                Spacer(minLength: 0)
                trailing
            }
            .foregroundStyle(Theme.accent)
            .padding(.horizontal, ThemeSpace.related)
        }
        .frame(height: Self.barHeight)
    }

    @ViewBuilder
    private var header: some View {
        if !search.isOpen {
            VStack(alignment: .leading, spacing: 0) {
                titleMenu(large: true)
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.related)
                    .opacity(isCollapsed ? 0 : 1)
                    .accessibilityHidden(isCollapsed)
                searchField
            }
        }
    }

    /// The view's name and the chevron of the menu that picks the view, at
    /// the large title's size or in the bar.
    private func titleMenu(large: Bool) -> some View {
        Menu {
            viewMenu
        } label: {
            HStack(spacing: ThemeSpace.compact) {
                title
                    .themeText(large ? .display : .heading)
                    .foregroundStyle(Theme.textPrimary)
                Image(systemName: "chevron.down")
                    .themeIcon(.small)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityHidden(true)
            }
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
        .accessibilityAddTraits(.isHeader)
    }

    /// The search field with its placeholder, which opens Search.
    private var searchField: some View {
        Button {
            search.isOpen = true
        } label: {
            HStack(spacing: ThemeSpace.compact) {
                Image(systemName: "magnifyingglass")
                    .themeIcon(.medium)
                Text("Search albums, tracks, composers, and works")
                    .lineLimit(1)
            }
            .themeText(.body)
            .foregroundStyle(Theme.textTertiary)
            .padding(.horizontal, ThemeSpace.related)
            .frame(maxWidth: .infinity, minHeight: IosSearchField.height, alignment: .leading)
            .background(Theme.tile, in: .rect(cornerRadius: ThemeRadius.control))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.related)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isSearchField)
    }
}

/// Search on a library screen: whether it holds the bar's place and the
/// text it finds, for as long as the screen's library is open.
@MainActor
@Observable
public final class IosLibrarySearch {
    /// Whether Search holds the bar's place.
    public var isOpen: Bool
    /// The text Search finds.
    public var text: String {
        didSet {
            if text != oldValue { tellFollower() }
        }
    }
    /// What the results hear each text through while they show.
    @ObservationIgnored
    private var follower: (@MainActor (String) -> Void)?

    public init(isOpen: Bool = false, text: String = "") {
        self.isOpen = isOpen
        self.text = text
    }

    /// Clear the text and close Search, as Cancel does.
    public func close() {
        text = ""
        isOpen = false
    }

    /// Hand `follower` the text there is now, and each new text as it is set,
    /// until `unfollow`. Empty text is no search, and reaches no follower.
    /// SwiftUI runs a view's `onChange` only a few times in one display frame
    /// and drops the later changes, so a view hears the text here.
    public func follow(_ follower: @escaping @MainActor (String) -> Void) {
        self.follower = follower
        tellFollower()
    }

    public func unfollow() {
        follower = nil
    }

    private func tellFollower() {
        if !text.isEmpty { follower?(text) }
    }
}

/// The library screen's search field.
private enum IosSearchField {
    /// The field's height, as the board draws it.
    static let height: CGFloat = 36
}

/// Search open in the library screen's bar's place: the field, which takes
/// the keyboard, with Clear while it has text, then Cancel, which clears the
/// text and closes Search. Its own view, so that the text and the keyboard
/// run its body alone.
private struct IosLibrarySearchBar: View {
    @CountsBody(IosLibrarySearchBar.self)
    private var countsBody

    @Bindable
    var search: IosLibrarySearch

    /// Whether the field takes the keyboard.
    @FocusState
    private var focused: Bool

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            HStack(spacing: ThemeSpace.compact) {
                Image(systemName: "magnifyingglass")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.textTertiary)
                    .accessibilityRepresentation { EmptyView() }
                TextField(
                    text: $search.text,
                    prompt: Text("Search albums, tracks, composers, and works")
                        .foregroundStyle(Theme.textTertiary)
                ) {
                    Text("Search")
                }
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
                .tint(Theme.accent)
                // A field with a prompt gives VoiceOver none of its label.
                .accessibilityLabel(Text("Search"))
                .focused($focused)
                .submitLabel(.search)
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                if !search.text.isEmpty {
                    Button {
                        search.text = ""
                    } label: {
                        Image(systemName: "xmark.circle.fill")
                            .themeIcon(.medium)
                            .foregroundStyle(Theme.textTertiary)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(Text("Clear"))
                }
            }
            .padding(.horizontal, ThemeSpace.related)
            .frame(maxWidth: .infinity, minHeight: IosSearchField.height, alignment: .leading)
            .background(Theme.tile, in: .rect(cornerRadius: ThemeRadius.control))
            IosButton(Text("Cancel"), kind: .plain) {
                search.close()
            }
        }
        .padding(.top, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.related)
        .onAppear { focused = true }
        .countsLayout(countsBody)
    }
}

/// The height of a view that a view measures into it, which only the
/// closures that use it read, so that its changes run no body of the view
/// that holds it.
@MainActor
@Observable
private final class IosMeasuredHeight {
    var value: CGFloat = 0
}
