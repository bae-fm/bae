import BaeKit
import SwiftUI

/// A library screen on an iPhone: the bar with its actions (`trailing`: the
/// Activity button, More and the person's picture); the view's name as the
/// large title, which opens the menu that picks the view (`viewMenu`); the
/// search field under it; the content; and the mini player over the foot
/// (`nowPlaying`). Once the content scrolls under the bar, the title moves
/// into the bar and the search field scrolls away. Content that fills what is
/// left of the screen, such as a notice centred in it, takes
/// `iosFillsScreen()`.
struct IosLibraryScreen<
    Trailing: View,
    ViewMenu: View,
    Content: View,
    NowPlaying: View
>: View {
    private let title: Text
    private let trailing: Trailing
    private let viewMenu: ViewMenu
    private let content: Content
    private let nowPlaying: NowPlaying

    /// Whether the content scrolled the large title under the bar.
    @State
    private var isCollapsed = false
    /// The height of the title and the search field over the content.
    @State
    private var headerHeight: CGFloat = 0

    /// The search field's height, as the board draws it.
    private static var searchFieldHeight: CGFloat { 36 }
    /// The bar's height, as UIKit's navigation bar draws it.
    private static var barHeight: CGFloat { 44 }

    init(
        _ title: Text,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder viewMenu: () -> ViewMenu,
        @ViewBuilder content: () -> Content,
        @ViewBuilder nowPlaying: () -> NowPlaying
    ) {
        self.title = title
        self.trailing = trailing()
        self.viewMenu = viewMenu()
        self.content = content()
        self.nowPlaying = nowPlaying()
    }

    var body: some View {
        VStack(spacing: 0) {
            bar
            GeometryReader { screen in
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        header
                            .onGeometryChange(for: CGFloat.self) {
                                $0.size.height
                            } action: {
                                headerHeight = $0
                            }
                        content
                            .frame(maxWidth: .infinity, alignment: .top)
                            .environment(
                                \.iosScreenRemainingHeight,
                                max(0, screen.size.height - headerHeight)
                            )
                    }
                }
                // Never collapsed before the header has measured itself: the
                // content starts at its top, so the answer is false until the
                // first scroll, which reads the measured height.
                .onScrollGeometryChange(for: Bool.self) { geometry in
                    headerHeight > 0
                        && geometry.contentOffset.y + geometry.contentInsets.top
                            > headerHeight - Self.searchFieldHeight
                } action: { _, collapsed in
                    isCollapsed = collapsed
                }
            }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) { nowPlaying }
        .foregroundStyle(Theme.textPrimary)
        .background(Theme.background)
        .toolbar(.hidden, for: .navigationBar)
    }

    private var bar: some View {
        HStack(spacing: ThemeSpace.group) {
            Spacer(minLength: 0)
            trailing
        }
        .foregroundStyle(Theme.accent)
        .padding(.horizontal, ThemeSpace.related)
        .frame(height: Self.barHeight)
        .overlay {
            if isCollapsed {
                titleMenu(large: false)
            }
        }
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: 0) {
            titleMenu(large: true)
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.bottom, ThemeSpace.related)
                .opacity(isCollapsed ? 0 : 1)
                .accessibilityHidden(isCollapsed)
            searchField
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

    /// The search field, drawn with its placeholder.
    private var searchField: some View {
        HStack(spacing: ThemeSpace.compact) {
            Image(systemName: "magnifyingglass")
                .themeIcon(.medium)
            Text("Search albums, tracks, composers, and works")
                .lineLimit(1)
        }
        .themeText(.body)
        .foregroundStyle(Theme.textSecondary)
        .padding(.horizontal, ThemeSpace.related)
        .frame(maxWidth: .infinity, minHeight: Self.searchFieldHeight, alignment: .leading)
        .background(Theme.tile, in: .rect(cornerRadius: ThemeRadius.control))
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.related)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isSearchField)
    }
}
