import BaeKit
import SwiftUI
import UIKit

/// A screen's navigation bar, 44 points tall: the back button in the accent,
/// named by where it goes (`back`, such as Settings), the `title` centred, or under the
/// bar at the large title's size (`large`) on a screen at the top of its
/// stack, and the screen's own actions at the end (`trailing`). The back
/// button closes the screen, or runs the environment's `iosBack` on a screen
/// no navigation stack pushed. `IosScreen` draws it when the screen has a
/// title or a back button.
///
/// A person's page shows the person (`person`) in the bar in the title's
/// place: their small round picture and name, at the strength the person's
/// `strength` gives, as the header scrolls under the bar.
///
/// bae draws its own because the system's bar draws the back button as a
/// glyph alone on glass, where the design system's names where it goes.
struct IosNavBar<Trailing: View>: View {
    @CountsBody(IosNavBar.self)
    private var countsBody

    private let title: Text?
    private let isLarge: Bool
    private let back: Text?
    private let person: IosBarPerson?
    private let trailing: Trailing

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosBack)
    private var iosBack

    /// The bar's height, as UIKit's navigation bar draws it.
    private static var height: CGFloat { 44 }
    /// The share of the bar's width an inline title may take.
    private static var titleShare: CGFloat { 0.6 }

    init(
        _ title: Text?,
        large: Bool = false,
        back: Text? = nil,
        person: IosBarPerson? = nil,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.title = title
        self.person = person
        self.isLarge = large
        self.back = back
        self.trailing = trailing()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            bar
            if isLarge, let title {
                title
                    .themeText(.display)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.leading)
                    .accessibilityAddTraits(.isHeader)
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.related)
            }
        }
        .countsLayout(countsBody)
    }

    private var bar: some View {
        HStack(spacing: 0) {
            if let back {
                Button {
                    if let iosBack {
                        iosBack()
                    }
                    else {
                        dismiss()
                    }
                } label: {
                    HStack(spacing: ThemeSpace.inline) {
                        Image(systemName: "chevron.backward")
                            .themeIcon(.large)
                        back.themeText(.body)
                    }
                    .foregroundStyle(Theme.accent)
                    // The button is the chevron's and the words' whole box,
                    // to a finger and to VoiceOver, as the board's is.
                    .contentShape([.interaction, .accessibility], .rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(back)
                .accessibilitySortPriority(2)
            }
            Spacer(minLength: 0)
            HStack(spacing: ThemeSpace.group) { trailing }
                .foregroundStyle(Theme.accent)
        }
        .padding(.horizontal, ThemeSpace.related)
        .frame(height: Self.height)
        .overlay {
            if let person {
                IosBarPersonTitle(person: person)
                    .accessibilitySortPriority(1)
                    .containerRelativeFrame(.horizontal) { width, _ in
                        width * Self.titleShare
                    }
            }
            else if !isLarge, let title {
                title
                    .themeText(.heading)
                    .foregroundStyle(Theme.textPrimary)
                    .lineLimit(1)
                    .accessibilityAddTraits(.isHeader)
                    .accessibilitySortPriority(1)
                    .containerRelativeFrame(.horizontal) { width, _ in
                        width * Self.titleShare
                    }
            }
        }
        // VoiceOver reads the bar leading to trailing, as the boards do: the
        // actions' 44-point frames start above the back button's and the
        // title's boxes, so their tops alone would put the actions first.
        .accessibilityElement(children: .contain)
    }
}

/// How far a person's page has scrolled and how tall its header is, which
/// the bar's person title reads in UIKit: the title watches the page's scroll
/// view and sets its own strength as the view scrolls, so no frame of the
/// scroll reaches a SwiftUI view. The page's header writes its height, and
/// the page's scroll view anchor writes the scroll view.
@MainActor
final class IosPersonScroll {
    /// The page's scroll view, once the page has put it here.
    var scrollView: UIScrollView? {
        didSet {
            offsetObservation = scrollView?
                .observe(\.contentOffset) { [weak self] _, _ in
                    MainActor.assumeIsolated { self?.onStrength?(self?.strength ?? 0) }
                }
            onStrength?(strength)
        }
    }

    /// The header's height, in points; 0 until it is laid out.
    var headerHeight: CGFloat = 0 {
        didSet { onStrength?(strength) }
    }

    /// What the bar's title runs with the new strength, whenever the page
    /// scrolls or its header changes height.
    var onStrength: ((Double) -> Void)?

    private var offsetObservation: NSKeyValueObservation?

    /// How much of the header has gone, 0 to 1.
    var strength: Double {
        guard let scrollView, headerHeight > 0 else { return 0 }
        let offset = max(0, scrollView.contentOffset.y + scrollView.adjustedContentInset.top)
        return Double(min(1, offset / headerHeight))
    }
}

/// The person a person's page shows in its bar.
struct IosBarPerson {
    let name: String
    let picture: ImageContent?
    let scroll: IosPersonScroll
}

/// The person's small picture and name, centred, at the strength of how much
/// of the page's header has scrolled away. The title's view controller sets
/// its view's strength from the page's scroll, in UIKit, and its content is
/// drawn once.
private struct IosBarPersonTitle: UIViewControllerRepresentable {
    let person: IosBarPerson

    func makeUIViewController(context: Context) -> IosBarPersonTitleController {
        let controller = IosBarPersonTitleController(scroll: person.scroll)
        update(controller, context: context)
        return controller
    }

    func updateUIViewController(
        _ controller: IosBarPersonTitleController,
        context: Context
    ) {
        update(controller, context: context)
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiViewController controller: IosBarPersonTitleController,
        context _: Context
    ) -> CGSize? {
        controller.host.sizeThatFits(
            in: CGSize(
                width: proposal.width ?? UIView.layoutFittingExpandedSize.width,
                height: UIView.layoutFittingExpandedSize.height
            )
        )
    }

    private func update(_ controller: IosBarPersonTitleController, context: Context) {
        controller.titleView.accessibilityLabel = person.name
        controller.host.show(
            IosBarPersonTitleContent(person: person),
            environment: context.environment
        )
    }
}

private struct IosBarPersonTitleContent: View {
    @CountsBody(IosBarPersonTitleContent.self)
    private var countsBody

    let person: IosBarPerson

    /// The side of the person's picture in the bar.
    static var picture: CGFloat { 24 }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        HStack(spacing: ThemeSpace.related) {
            Artwork(person.picture, round: true)
                .frame(width: Self.picture, height: Self.picture)
            Text(verbatim: person.name)
                .themeText(.heading)
                .foregroundStyle(Theme.textPrimary)
                .lineLimit(1)
        }
    }
}

final class IosBarPersonTitleController: UIViewController {
    let host = IosHostedContent()
    let titleView = IosBarPersonTitleView()
    private let scroll: IosPersonScroll

    init(scroll: IosPersonScroll) {
        self.scroll = scroll
        super.init(nibName: nil, bundle: nil)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func loadView() {
        view = titleView
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        // The title's own view is what VoiceOver reads, not what it hosts.
        host.view.accessibilityElementsHidden = true
        host.embed(in: self)
        scroll.onStrength = { [weak self] strength in self?.show(strength) }
        show(scroll.strength)
    }

    /// The title at `strength`: wholly drawn, and read by VoiceOver, only
    /// once the header has wholly gone.
    private func show(_ strength: Double) {
        titleView.alpha = strength
        titleView.isAccessibilityElement = strength >= 1
    }
}

/// The title's view, which VoiceOver reads as one heading: the person's name,
/// framed where the name is drawn, beside the picture.
final class IosBarPersonTitleView: UIView {
    override init(frame: CGRect) {
        super.init(frame: frame)
        isUserInteractionEnabled = false
        accessibilityTraits = [.header, .staticText]
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var accessibilityFrame: CGRect {
        get {
            let picture = IosBarPersonTitleContent.picture + ThemeSpace.related
            var name = bounds
            name.size.width = max(0, bounds.width - picture)
            if effectiveUserInterfaceLayoutDirection == .leftToRight {
                name.origin.x += picture
            }
            return UIAccessibility.convertToScreenCoordinates(name, in: self)
        }
        set {}
    }
}

/// A view in the page's scroll content that tells the page's `IosPersonScroll`
/// which scroll view the content is in.
struct IosPersonScrollAnchor: UIViewRepresentable {
    let scroll: IosPersonScroll

    func makeUIView(context _: Context) -> Anchor {
        let anchor = Anchor()
        anchor.scroll = scroll
        return anchor
    }

    func updateUIView(_ anchor: Anchor, context _: Context) {
        anchor.scroll = scroll
    }

    final class Anchor: UIView {
        var scroll: IosPersonScroll?

        override func didMoveToWindow() {
            super.didMoveToWindow()
            guard window != nil else {
                scroll?.scrollView = nil
                return
            }
            var ancestor = superview
            while let view = ancestor, !(view is UIScrollView) {
                ancestor = view.superview
            }
            guard let scrollView = ancestor as? UIScrollView else {
                preconditionFailure("the person page's anchor is in the page's scroll view")
            }
            scroll?.scrollView = scrollView
        }
    }
}

extension IosNavBar where Trailing == EmptyView {
    init(
        _ title: Text?,
        large: Bool = false,
        back: Text? = nil
    ) {
        self.init(title, large: large, back: back) {
            EmptyView()
        }
    }
}
