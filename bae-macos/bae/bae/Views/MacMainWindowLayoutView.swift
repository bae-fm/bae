import AppKit
import BaeKit
import SwiftUI

private func makeHostingView() -> NSHostingView<AnyView> {
    let view = NSHostingView(rootView: AnyView(EmptyView()))
    view.sizingOptions = [.intrinsicContentSize]
    view.safeAreaRegions = []
    return view
}

/// The main window's parts as AppKit lays them out: the title bar across the
/// top, the active section and the docked side pane side by side under it,
/// and the now playing bar along the bottom, each in a hosting view. The
/// window's `MotionClock` sets the section's and the pane's frames on every
/// frame the pane moves, in the callback that lays the album grid out, so
/// that the pane, the section and the cards move on one clock.
final class MacMainWindowLayoutView: NSView {
    override var isFlipped: Bool { true }

    let clock = MotionClock()
    private let titleBar = makeHostingView()
    private let content = makeHostingView()
    private let queuePanel = makeHostingView()
    private let nowPlayingBar = makeHostingView()

    private var parts: MacMainWindowParts?
    private var hosted: HostedEnvironment?
    /// Whether the side pane is open, or opening.
    private var sidePaneShown = false
    /// How far the pane has come, 0 closed to 1 open, when no motion runs.
    private var paneShare: CGFloat = 0
    /// A pane's motion has begun and its first layout has not run: that
    /// layout mounts the pane's content, and can take longer than a frame.
    private var awaitsPaneLayout = false
    /// The first layout of the pane's motion has run: the motion begins at
    /// the next frame, so that the layout does not use up its first frames.
    private var rebasesPane = false
    private var appliedContentRest: MainContentRest??
    private var appliedPaneMounted: Bool?

    override init(frame: NSRect) {
        super.init(frame: frame)
        // The accessibility tree reads the title bar, the section, the side
        // pane, then the bar, as the boards do.
        for part in [titleBar, content, queuePanel, nowPlayingBar] {
            addSubview(part)
        }
        clock.attach(to: self)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes the parts and whether the side pane is open. A change of the
    /// pane starts its motion, from the place it has now.
    func take(
        _ parts: MacMainWindowParts,
        showSidePane: Bool,
        hosted: HostedEnvironment
    ) {
        let first = self.parts == nil
        self.parts = parts
        self.hosted = hosted
        if first {
            sidePaneShown = showSidePane
            paneShare = showSidePane ? 1 : 0
        }
        else if showSidePane != sidePaneShown {
            sidePaneShown = showSidePane
            movePane(to: showSidePane ? 1 : 0)
        }
        appliedContentRest = nil
        appliedPaneMounted = nil
        needsLayout = true
    }

    private func movePane(to share: Double) {
        clock.refresh()
        let now = clock.time
        let from = clock.paneTrack?.value(at: now) ?? Double(paneShare)
        let speed = clock.paneTrack?.speed(at: now) ?? 0
        clock.paneTrack = SpringTrack(
            QueuePanelMotion.spring,
            from: from,
            to: share,
            start: now,
            velocity: speed
        )
        awaitsPaneLayout = true
        clock.follow(self) { [weak self] time in
            MainActor.assumeIsolated { self?.tick(at: time) }
        }
    }

    private func tick(at time: CFTimeInterval) {
        if rebasesPane, let track = clock.paneTrack {
            rebasesPane = false
            clock.paneTrack = SpringTrack(
                track.spring,
                from: track.from,
                to: track.to,
                start: time,
                velocity: track.velocity
            )
        }
        needsLayout = true
        layoutSubtreeIfNeeded()
    }

    // MARK: Layout

    /// How far the pane has come at the clock's time; ends its motion once
    /// the spring has settled.
    private func currentPaneShare() -> CGFloat {
        guard let track = clock.paneTrack else { return paneShare }
        if track.isSettled(at: clock.time) {
            paneShare = CGFloat(track.to)
            clock.paneTrack = nil
            clock.stopFollowing(self)
            #if DEBUG
                // After this frame's layout, which draws the pane at rest.
                let event: UiTestEvent =
                    sidePaneShown ? .sidePaneOpened : .sidePaneClosed
                event.emit()
            #endif
            return paneShare
        }
        return CGFloat(track.value(at: clock.time))
    }

    override func layout() {
        super.layout()
        guard let parts else { return }
        defer {
            if awaitsPaneLayout {
                awaitsPaneLayout = false
                rebasesPane = true
            }
        }
        let share = currentPaneShare()
        clock.appliedPaneShare = Double(share)
        let width = bounds.width
        let titleHeight =
            titleBar
            .fittingSize.height
        let barHeight =
            nowPlayingBar
            .fittingSize.height
        let middleHeight = max(0, bounds.height - titleHeight - barHeight)
        let paneWidth = MacSidePaneLayout.width

        applyRoots(parts, width: width, paneWidth: paneWidth)

        titleBar.frame = CGRect(x: 0, y: 0, width: width, height: titleHeight)
        content.frame = CGRect(
            x: 0,
            y: titleHeight,
            width: width - share * paneWidth,
            height: middleHeight
        )
        queuePanel.frame = CGRect(
            x: width - share * paneWidth,
            y: titleHeight,
            width: paneWidth,
            height: middleHeight
        )
        nowPlayingBar.frame = CGRect(
            x: 0,
            y: bounds.height - barHeight,
            width: width,
            height: barHeight
        )
        // The hosting views lay their SwiftUI roots out at their new sizes
        // before the next commit, so the section and the grid in it show
        // this frame's size.
        for part in [titleBar, content, queuePanel, nowPlayingBar] {
            part.layoutSubtreeIfNeeded()
        }
    }

    /// Gives each hosting view its root, once the root has changed: the
    /// section's with the width it lays out for, the pane's while it is
    /// open or moving.
    private func applyRoots(
        _ parts: MacMainWindowParts,
        width: CGFloat,
        paneWidth: CGFloat
    ) {
        let rest = MainContentRest(
            width: width - (sidePaneShown ? paneWidth : 0),
            sidePaneShown: sidePaneShown
        )
        if appliedContentRest != .some(rest) {
            appliedContentRest = .some(rest)
            titleBar.rootView = root(parts.titleBar)
            content.rootView = root(
                parts.content.environment(\.mainContentRest, rest)
                    .environment(\.motionClock, clock)
            )
            nowPlayingBar.rootView = root(parts.nowPlayingBar)
        }
        let paneMounted = sidePaneShown || clock.paneTrack != nil
        if appliedPaneMounted != paneMounted {
            appliedPaneMounted = paneMounted
            queuePanel.rootView =
                paneMounted ? root(parts.queuePanel) : AnyView(EmptyView())
        }
        queuePanel.isHidden = !paneMounted
    }

    private func root(_ view: some View) -> AnyView {
        guard let hosted else { return AnyView(view) }
        return hosted.install(on: AnyView(view))
    }
}

/// The views of the main window's four parts.
struct MacMainWindowParts {
    let titleBar: AnyView
    let content: AnyView
    let queuePanel: AnyView
    let nowPlayingBar: AnyView
}

/// The main window's layout in AppKit (`MacMainWindowLayoutView`).
struct MacMainWindowLayout: NSViewRepresentable {
    let showSidePane: Bool
    let parts: MacMainWindowParts

    func makeNSView(context: Context) -> MacMainWindowLayoutView {
        MacMainWindowLayoutView()
    }

    func updateNSView(
        _ view: MacMainWindowLayoutView,
        context: Context
    ) {
        view.take(
            parts,
            showSidePane: showSidePane,
            hosted: context.environment.hostedEnvironment
        )
    }
}
