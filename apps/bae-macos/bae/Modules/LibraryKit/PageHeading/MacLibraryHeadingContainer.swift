import AlbumGrid
import AppKit
import LibraryKit
import MacServices
import SwiftUI

/// The library's heading over its pages other than the album grid, which
/// collapses as the page's scroll views stand (`LibraryPageScrolls`).
public struct MacLibraryHeadingContainer: NSViewRepresentable {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    let controls: AnyView
    let scrolls: LibraryPageScrolls

    public init(
        controls: AnyView,
        scrolls: LibraryPageScrolls
    ) {
        self.controls = controls
        self.scrolls = scrolls
    }

    public func makeNSView(context: Context) -> MacLibraryHeadingContainerNSView
    {
        MacLibraryHeadingContainerNSView(scrolls: scrolls)
    }

    public func updateNSView(
        _ view: MacLibraryHeadingContainerNSView,
        context: Context
    ) {
        let mode = uiStore.libraryBrowserMode
        let back = session.backTarget(in: mode)
            .flatMap { target in
                session.backStep(in: mode)
                    .map { step in
                        let destination = MacLibraryBack.Destination(
                            target: target,
                            step: step
                        )
                        return MacLibraryHeadingContent.Back(
                            id: destination,
                            view: AnyView(
                                MacLibraryBack(destination: destination)
                            )
                        )
                    }
            }
        let content: MacLibraryHeadingContent
        if !uiStore.libraryPages.isEmpty, let back {
            content = .backAlone(back)
        }
        else {
            content = .full(back: back, controls: controls)
        }
        view.heading.show(
            content,
            hosted: context.environment.hostedEnvironment
        )
        #if DEBUG
            context.environment.motionRecorder?.did(.pageHeadingInput)
            view.heading.recorder = context.environment.motionRecorder
        #endif
    }

    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: MacLibraryHeadingContainerNSView,
        context: Context
    ) -> CGSize? {
        // The heading has no width of its own: it spans the width it is
        // given, and asked for none it takes SwiftUI's default.
        guard let width = proposal.width else { return nil }
        return CGSize(width: width, height: nsView.height)
    }
}

/// The heading over the Library's page: in its own layout pass it reads how
/// far the page's scroll views collapse it, from the clip view of the one
/// that leads, and lays the heading out there. A scroll that moves the
/// collapse changes the heading's height, which the Library lays out again;
/// it changes no SwiftUI view's input.
public final class MacLibraryHeadingContainerNSView: NSView {
    public override var isFlipped: Bool { true }

    let heading = MacLibraryHeading()
    private let scrolls: LibraryPageScrolls

    init(scrolls: LibraryPageScrolls) {
        self.scrolls = scrolls
        super.init(frame: .zero)
        addSubview(heading)
        heading.onResize = { [weak self] in self?.resized() }
        scrolls.onChange = { [weak self] in self?.scrollsChanged() }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// The heading's height at the collapse the page's scroll views give.
    var height: CGFloat {
        heading.height(collapse: scrolls.collapse)
    }

    public override var intrinsicContentSize: NSSize {
        NSSize(width: NSView.noIntrinsicMetric, height: height)
    }

    public override func layout() {
        super.layout()
        heading.collapse = scrolls.collapse
        heading.frame = bounds
    }

    /// Another scroll view leads, or the one that leads moved: the heading
    /// lays out again when that moves its collapse.
    private func scrollsChanged() {
        guard scrolls.collapse != heading.collapse else { return }
        resized()
    }

    private func resized() {
        invalidateIntrinsicContentSize()
        needsLayout = true
    }
}
