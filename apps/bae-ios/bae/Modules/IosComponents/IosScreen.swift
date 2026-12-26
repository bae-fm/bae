import BaeKit
import BaeKitViews
import SwiftUI

/// One iPhone screen: its navigation bar when it has a `title` or a `back`
/// button (`IosNavBar`: `large`, `back`, `trailing`, such as an
/// `IosPullDownButton` that shows the screen's current choice), then its
/// content from the top, on the screen's background. The system draws the
/// status bar, the home indicator and the keyboard, and fits the screen in
/// the space above the keyboard. Settings screens hold `IosSection`s of
/// `IosList`s. An `IosAlert` in the screen's overlay draws over the whole
/// screen, the bars included. A screen pushed on a navigation stack closes
/// with a swipe from the leading edge, as iOS's own screens do.
public struct IosScreen<Trailing: View, Content: View>: View {
    @CountsBody(IosScreen.self)
    private var countsBody

    private let title: Text?
    private let isLarge: Bool
    private let back: Text?
    private let bar: IosNavBarContent<Trailing>
    private let content: Content

    /// What the back button runs, which the swipe back sets: the swipe back
    /// reads the environment's dismiss action, whose changes would rerun this
    /// body if the screen read the action itself.
    @State
    private var goBack = LatestAction<() -> Void>({})

    public init(
        _ title: Text? = nil,
        large: Bool = false,
        back: Text? = nil,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content
    ) {
        self.init(
            title,
            large: large,
            back: back,
            bar: .fixed(nil, trailing()),
            content: content
        )
    }

    /// Read the bar's subject and controls where SwiftUI draws the bar.
    public init(
        back: Text,
        reading bar: @escaping @MainActor () -> (IosBarSubject?, Trailing),
        @ViewBuilder content: () -> Content
    ) {
        self.init(nil, large: false, back: back, bar: .reading(bar), content: content)
    }

    init(
        _ title: Text?,
        large: Bool,
        back: Text?,
        bar: IosNavBarContent<Trailing>,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.isLarge = large
        self.back = back
        self.bar = bar
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: 0) {
            if title != nil || back != nil {
                IosNavBar(
                    title,
                    large: isLarge,
                    back: back,
                    content: bar,
                    goBack: goBack
                )
            }
            // One stack from the top: a frame on several views would give each
            // an equal share of the height.
            VStack(spacing: 0) {
                content
            }
            .frame(
                maxWidth: .infinity,
                maxHeight: .infinity,
                alignment: .top
            )
        }
        .foregroundStyle(Theme.textPrimary)
        .background(Theme.background)
        .toolbar(.hidden, for: .navigationBar)
        .iosSwipeBack(goBack)
        .countsLayout(countsBody)
    }
}

extension IosScreen where Trailing == EmptyView {
    public init(
        _ title: Text? = nil,
        large: Bool = false,
        back: Text? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.init(
            title,
            large: large,
            back: back,
            trailing: { EmptyView() },
            content: content
        )
    }
}
