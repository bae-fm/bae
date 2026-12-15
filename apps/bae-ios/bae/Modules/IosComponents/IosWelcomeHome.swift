import BaeKit
import BaeKitViews
import SwiftUI

/// The welcome screen's content, in an `IosScreen` with no title: the logo
/// and the tagline over Your libraries (`libraries`), the libraries on this
/// iPhone, then `children`, centred in the screen and scrolled when they
/// outgrow it. `empty` draws an iPhone with no library: a larger logo
/// centred in the space over `IosWelcomeActions`.
public struct IosWelcomeHome<Libraries: View, Children: View>: View {
    @CountsBody(IosWelcomeHome.self)
    private var countsBody

    private let actions: IosWelcomeActions?
    private let libraries: Libraries
    private let children: Children

    /// The logo's width over the libraries, and alone on a new iPhone.
    private static var logoSize: CGFloat { 96 }
    private static var emptyLogoSize: CGFloat { 150 }

    public init(
        @ViewBuilder libraries: () -> Libraries,
        @ViewBuilder children: () -> Children
    ) {
        self.actions = nil
        self.libraries = libraries()
        self.children = children()
    }

    public var body: some View {
        Group {
            if let actions {
                VStack(spacing: 0) {
                    VStack(spacing: ThemeSpace.edge) {
                        Logo(size: Self.emptyLogoSize, bob: true, glow: true)
                        tagline
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    actions
                }
                .padding(.bottom, ThemeSpace.section)
            }
            else {
                GeometryReader { screen in
                    ScrollView {
                        VStack(spacing: 0) {
                            Logo(size: Self.logoSize, bob: true, glow: true)
                            tagline
                            libraries
                            children
                        }
                        .padding(.bottom, ThemeSpace.page)
                        .frame(maxWidth: .infinity, minHeight: screen.size.height)
                    }
                    .scrollBounceBehavior(.basedOnSize)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private var tagline: some View {
        Text("Your music, everywhere")
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.center)
            .padding(.top, ThemeSpace.group)
            .padding(.horizontal, ThemeSpace.page)
    }
}

extension IosWelcomeHome where Libraries == EmptyView, Children == EmptyView {
    /// An iPhone with no library: the larger logo over `actions`.
    public init(empty actions: IosWelcomeActions) {
        self.actions = actions
        self.libraries = EmptyView()
        self.children = EmptyView()
    }
}
