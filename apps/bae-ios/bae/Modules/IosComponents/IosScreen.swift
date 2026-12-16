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
    private let subject: IosBarSubject?
    private let trailing: BodyInput<Trailing>
    private let content: BodyInput<Content>

    private enum BodyInput<Value: View> {
        case built(Value)
        case build(@MainActor () -> Value)

        @MainActor
        var value: Value {
            switch self {
            case .built(let value): value
            case .build(let build): build()
            }
        }
    }

    public init(
        _ title: Text? = nil,
        large: Bool = false,
        back: Text? = nil,
        subject: IosBarSubject? = nil,
        @ViewBuilder trailing: () -> Trailing,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.isLarge = large
        self.back = back
        self.subject = subject
        self.trailing = .built(trailing())
        self.content = .built(content())
    }

    /// Read live inputs in the screen, without invalidating the caller when
    /// the trailing controls or content change.
    public init(
        _ title: Text,
        back: Text,
        @ViewBuilder liveTrailing: @escaping @MainActor () -> Trailing,
        @ViewBuilder liveContent: @escaping @MainActor () -> Content
    ) {
        self.title = title
        self.back = back
        self.isLarge = false
        self.subject = nil
        self.trailing = .build(liveTrailing)
        self.content = .build(liveContent)
    }

    public var body: some View {
        VStack(spacing: 0) {
            if title != nil || back != nil {
                IosNavBar(
                    title,
                    large: isLarge,
                    back: back,
                    subject: subject
                ) {
                    trailing.value
                }
            }
            content.value
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .top
                )
        }
        .foregroundStyle(Theme.textPrimary)
        .background(Theme.background)
        .toolbar(.hidden, for: .navigationBar)
        .iosSwipeBack()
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
