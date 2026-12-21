import BaeKit
import BaeKitViews
import IosServices
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosPageScrollAnchor")

enum IosNavBarContent<Trailing: View> {
    case fixed(IosBarSubject?, Trailing)
    case reading(@MainActor (DismissAction) -> (IosBarSubject?, Trailing))
}

/// A screen's navigation bar, 44 points tall: the back button in the accent,
/// named by where it goes (`back`, such as Settings), the `title` centred, or under the
/// bar at the large title's size (`large`) on a screen at the top of its
/// stack, and the screen's own actions at the end (`trailing`). The back
/// button closes the screen, or runs the environment's `iosBack` on a screen
/// no navigation stack pushed. `IosScreen` draws it when the screen has a
/// title or a back button.
///
/// A page about one thing shows its subject (`subject`) in the bar in the
/// title's place: its small picture, in the shape the page's header draws it,
/// and its name, at the strength the page's scroll gives, as the header
/// scrolls under the bar.
///
/// bae draws its own because the system's bar draws the back button as a
/// glyph alone on glass, where the design system's names where it goes.
struct IosNavBar<Trailing: View>: View {
    @CountsBody(IosNavBar.self)
    private var countsBody

    private let title: Text?
    private let isLarge: Bool
    private let back: Text?
    private let content: IosNavBarContent<Trailing>

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosBack)
    private var iosBack

    init(
        _ title: Text?,
        large: Bool,
        back: Text?,
        content: IosNavBarContent<Trailing>
    ) {
        self.title = title
        self.isLarge = large
        self.back = back
        self.content = content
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
        let (subject, trailing) =
            switch content {
            case .fixed(let subject, let trailing): (subject, trailing)
            case .reading(let read): read(dismiss)
            }
        return IosNavBarLayout {
            HStack {
                if let back {
                    Button {
                        if let iosBack {
                            iosBack.run()
                        }
                        else {
                            dismiss()
                        }
                    } label: {
                        HStack(spacing: ThemeSpace.inline) {
                            Image(systemName: "chevron.backward")
                                .themeIcon(.large)
                                .layoutPriority(1)
                            back.themeText(.body)
                                .lineLimit(1)
                        }
                        .foregroundStyle(Theme.accent)
                        // The button includes both the chevron and the words.
                        .contentShape([.interaction, .accessibility], .rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(back)
                    .accessibilitySortPriority(2)
                }
            }
            ZStack {
                if let subject {
                    IosBarSubjectTitle(subject: subject)
                        .accessibilitySortPriority(1)
                }
                else if !isLarge, let title {
                    title
                        .themeText(.heading)
                        .foregroundStyle(Theme.textPrimary)
                        .lineLimit(1)
                        .accessibilityAddTraits(.isHeader)
                        .accessibilitySortPriority(1)
                }
            }
            .frame(minWidth: 0, maxWidth: .infinity)
            .clipped()
            HStack(spacing: ThemeSpace.group) { trailing }
                .foregroundStyle(Theme.accent)
        }
        // VoiceOver reads the bar leading to trailing, as the boards do: the
        // actions' 44-point frames start above the back button's and the
        // title's boxes, so their tops alone would put the actions first.
        .accessibilityElement(children: .contain)
    }
}

/// The center title has equal room on both sides, sized for the wider set of controls.
private struct IosNavBarLayout: Layout {
    private let height: CGFloat = 44
    private let titleShare: CGFloat = 0.6
    private let inset = ThemeSpace.related
    private let titleGap = ThemeSpace.inline

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache _: inout Void
    ) -> CGSize {
        if let width = proposal.width, width.isFinite {
            return CGSize(width: width, height: height)
        }
        let sideWidth = max(
            subviews[0].sizeThatFits(.unspecified).width,
            subviews[2].sizeThatFits(.unspecified).width
        )
        let titleWidth = subviews[1].sizeThatFits(.unspecified).width
        let idealWidth = max(
            titleWidth / titleShare,
            titleWidth + 2 * (inset + titleGap + sideWidth)
        )
        return CGSize(width: idealWidth, height: height)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout Void
    ) {
        let leading = subviews[0]
        let title = subviews[1]
        let trailing = subviews[2]
        let contentWidth = max(0, bounds.width - 2 * inset)
        let trailingIdeal = trailing.sizeThatFits(.unspecified).width
        // Each side can use half the bar and the space its opposite leaves free.
        let leadingWidth = min(
            leading.sizeThatFits(.unspecified).width,
            max(contentWidth / 2, contentWidth - trailingIdeal)
        )
        let trailingWidth = min(trailingIdeal, contentWidth - leadingWidth)
        let titleRoom = max(0, contentWidth - 2 * (titleGap + max(leadingWidth, trailingWidth)))
        leading.place(
            at: CGPoint(x: bounds.minX + inset, y: bounds.midY),
            anchor: .leading,
            proposal: ProposedViewSize(width: leadingWidth, height: height)
        )
        title.place(
            at: CGPoint(x: bounds.midX, y: bounds.midY),
            anchor: .center,
            proposal: ProposedViewSize(
                width: min(titleRoom, bounds.width * titleShare),
                height: height
            )
        )
        trailing.place(
            at: CGPoint(x: bounds.maxX - inset, y: bounds.midY),
            anchor: .trailing,
            proposal: ProposedViewSize(width: trailingWidth, height: height)
        )
    }
}

/// How far a page about one thing has scrolled and how tall its header is,
/// which the bar's subject title reads in UIKit: the title watches the page's
/// scroll view and sets its own strength as the view scrolls, so no frame of
/// the scroll reaches a SwiftUI view. The page's header writes its height
/// (`iosPageHeader`), and the page's scroll view anchor writes the scroll
/// view.
@MainActor
public final class IosPageScroll {
    public init() {}

    /// The page's scroll view, once the page has put it here. The scroll
    /// view stays until it goes, though the anchor that named it leaves the
    /// window with the row of a list that has scrolled away.
    weak var scrollView: UIScrollView? {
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

extension View {
    /// Tells the page's `scroll` how tall this header is.
    public func iosPageHeader(_ scroll: IosPageScroll) -> some View {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            scroll.headerHeight = $0
        }
    }
}

/// What a page shows in its bar: the subject's name and, where it has one,
/// its picture. A subject with no picture shows its name alone.
public struct IosBarSubject {
    let name: String
    let picture: IosLibraryRowArt
    let scroll: IosPageScroll

    public init(
        name: String,
        picture: IosLibraryRowArt,
        scroll: IosPageScroll
    ) {
        self.name = name
        self.picture = picture
        self.scroll = scroll
    }
}

/// The subject's small picture and name, centred, at the strength of how much
/// of the page's header has scrolled away. The title's view controller sets
/// its view's strength from the page's scroll, in UIKit, and its content is
/// drawn once.
private struct IosBarSubjectTitle: UIViewControllerRepresentable {
    let subject: IosBarSubject

    func makeUIViewController(context: Context) -> IosBarSubjectTitleController {
        let controller = IosBarSubjectTitleController(scroll: subject.scroll)
        update(controller, context: context)
        return controller
    }

    func updateUIViewController(
        _ controller: IosBarSubjectTitleController,
        context: Context
    ) {
        update(controller, context: context)
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiViewController controller: IosBarSubjectTitleController,
        context _: Context
    ) -> CGSize? {
        controller.host.sizeThatFits(
            in: CGSize(
                width: proposal.width ?? UIView.layoutFittingExpandedSize.width,
                height: UIView.layoutFittingExpandedSize.height
            )
        )
    }

    private func update(_ controller: IosBarSubjectTitleController, context: Context) {
        controller.titleView.accessibilityLabel = subject.name
        controller.titleView.pictureWidth =
            subject.picture.isNone ? 0 : IosBarSubjectTitleContent.picture + ThemeSpace.related
        controller.host.show(
            IosBarSubjectTitleContent(subject: subject),
            environment: context.environment
        )
    }
}

private struct IosBarSubjectTitleContent: View {
    @CountsBody(IosBarSubjectTitleContent.self)
    private var countsBody

    let subject: IosBarSubject

    /// The side of the subject's picture in the bar.
    static var picture: CGFloat { 24 }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        HStack(spacing: ThemeSpace.related) {
            subject.picture.drawn(side: Self.picture)
            Text(verbatim: subject.name)
                .themeText(.heading)
                .foregroundStyle(Theme.textPrimary)
                .lineLimit(1)
        }
    }
}

final class IosBarSubjectTitleController: UIViewController {
    let host = IosHostedContent()
    let titleView = IosBarSubjectTitleView()
    private let scroll: IosPageScroll

    init(scroll: IosPageScroll) {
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

    /// The title at `strength`: drawn as far as the header has gone, and
    /// read by VoiceOver while it shows.
    private func show(_ strength: Double) {
        titleView.alpha = strength
        titleView.isAccessibilityElement = strength > 0
    }
}

/// The title's view, which VoiceOver reads as one heading: the subject's name,
/// framed where the name is drawn, beside the picture.
final class IosBarSubjectTitleView: UIView {
    /// The width the picture and the gap after it take, 0 for a name alone.
    var pictureWidth: CGFloat = 0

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
            var name = bounds
            name.size.width = max(0, bounds.width - pictureWidth)
            if effectiveUserInterfaceLayoutDirection == .leftToRight {
                name.origin.x += pictureWidth
            }
            return UIAccessibility.convertToScreenCoordinates(name, in: self)
        }
        set {}
    }
}

/// A view in the page's scroll content that tells the page's `IosPageScroll`
/// which scroll view the content is in.
public struct IosPageScrollAnchor: UIViewRepresentable {
    let scroll: IosPageScroll

    @Environment(BugReports.self)
    private var bugReports
    @Environment(SessionMessages.self)
    private var messages

    fileprivate struct Attachment {
        let scroll: IosPageScroll
        let reportMissingScrollView: @MainActor () -> Void
    }

    public init(
        scroll: IosPageScroll
    ) {
        self.scroll = scroll
    }

    public func makeUIView(context _: Context) -> Anchor {
        Anchor(attachment: attachment)
    }

    public func updateUIView(_ anchor: Anchor, context _: Context) {
        anchor.attachment = attachment
    }

    private var attachment: Attachment {
        Attachment(scroll: scroll) { [bugReports, messages] in
            // Present the alert after UIKit finishes attaching the view.
            Task {
                BugReports.reportAndTell(
                    "attach the page's scroll view",
                    detail: "the scroll anchor has no scroll view ancestor",
                    reporter: bugReports,
                    messages: messages,
                    logger: logger
                )
            }
        }
    }

    public final class Anchor: UIView {
        fileprivate var attachment: Attachment

        fileprivate init(attachment: Attachment) {
            self.attachment = attachment
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        public required init?(coder _: NSCoder) {
            fatalError("init(coder:) is not used")
        }

        public override func didMoveToWindow() {
            super.didMoveToWindow()
            guard window != nil else { return }
            var ancestor = superview
            while let view = ancestor, !(view is UIScrollView) {
                ancestor = view.superview
            }
            guard let scrollView = ancestor as? UIScrollView else {
                attachment.scroll.scrollView = nil
                attachment.reportMissingScrollView()
                return
            }
            attachment.scroll.scrollView = scrollView
        }
    }
}
