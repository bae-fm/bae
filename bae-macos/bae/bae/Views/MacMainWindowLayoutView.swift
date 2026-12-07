import AppKit
import BaeKit
import SwiftUI

/// The main window's parts as AppKit lays them out: the title bar across the
/// top, the active section and the docked side pane side by side under it,
/// and the now playing bar along the bottom, each in a hosting view. The
/// window's `MotionClock` sets the section's and the pane's frames on every
/// frame the pane moves, in the callback that lays the album grid out, so
/// that the pane, the section and the cards move on one clock. The window
/// measures the title bar and the now playing bar only when a bar reports
/// that its content's size changed, so no frame of a motion lays them out
/// to measure them.
final class MacMainWindowLayoutView: NSView {
    override var isFlipped: Bool { true }

    let clock = MotionClock()
    private let titleBar = ResizeReportingHostingView()
    private let content = NSHostingView<AnyView>.intrinsic()
    private let queuePanel = NSHostingView<AnyView>.intrinsic()
    private let nowPlayingBar = ResizeReportingHostingView()
    /// Each bar's height as the window last measured it, nil once the bar
    /// reports a new size.
    private var titleHeight: CGFloat?
    private var nowPlayingHeight: CGFloat?

    private var parts: MacMainWindowParts?
    private var hosted: HostedEnvironment?
    /// The window's recorder of motion, when a test made one.
    private var recorder: MotionRecorderHandle?
    /// Whether the side pane is open, or opening.
    private var sidePaneShown = false
    /// How far the pane has come, 0 closed to 1 open, when no motion runs.
    private var paneShare: CGFloat = 0
    /// The pane's motion begins at the frame after its first layout, which
    /// mounts the pane's content.
    private var paneStart = LateStart()
    /// Whether the hosting views have the roots of the parts the window took
    /// last.
    private var rootsApplied = false
    private var appliedPaneMounted: Bool?

    override init(frame: NSRect) {
        super.init(frame: frame)
        // The accessibility tree reads the title bar, the section, the side
        // pane, then the bar, as the boards do.
        for part in [titleBar, content, queuePanel, nowPlayingBar] {
            addSubview(part)
        }
        clock.attach(to: self)
        titleBar.onResize = { [weak self] in
            self?.titleHeight = nil
            self?.needsLayout = true
        }
        nowPlayingBar.onResize = { [weak self] in
            self?.nowPlayingHeight = nil
            self?.needsLayout = true
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes the parts and whether the side pane is open. A change of the
    /// pane starts its motion, from the place it has now.
    func take(
        _ parts: MacMainWindowParts,
        showSidePane: Bool,
        hosted: HostedEnvironment,
        recorder: MotionRecorderHandle?
    ) {
        let first = self.parts == nil
        self.parts = parts
        self.hosted = hosted
        self.recorder = recorder
        clock.recorder = recorder
        if first {
            sidePaneShown = showSidePane
            paneShare = showSidePane ? 1 : 0
        }
        else if showSidePane != sidePaneShown {
            sidePaneShown = showSidePane
            movePane(to: showSidePane ? 1 : 0)
        }
        rootsApplied = false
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
        paneStart.begin()
        clock.follow(self) { [weak self] time in
            MainActor.assumeIsolated { self?.tick(at: time) }
        }
    }

    private func tick(at time: CFTimeInterval) {
        if paneStart.frameCame(), let track = clock.paneTrack {
            clock.paneTrack = track.restarted(at: time)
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
                event.emit(to: recorder)
            #endif
            return paneShare
        }
        return CGFloat(track.value(at: clock.time))
    }

    override func layout() {
        super.layout()
        guard let parts else { return }
        defer { _ = paneStart.layoutRan() }
        let share = currentPaneShare()
        clock.appliedPaneShare = Double(share)
        let paneWidth = MacSidePaneLayout.width
        // The section lays itself out for the width it has once the pane
        // comes to rest, which its own layout pass reads from the clock.
        clock.contentRest = MainContentRest(
            narrowing: ((sidePaneShown ? 1 : 0) - share) * paneWidth,
            sidePaneShown: sidePaneShown
        )
        applyRoots(parts)
        let width = bounds.width
        let titleHeight = titleHeight ?? titleBar.fittingSize.height
        self.titleHeight = titleHeight
        let barHeight =
            nowPlayingHeight ?? nowPlayingBar.fittingSize.height
        nowPlayingHeight = barHeight
        let middleHeight = max(0, bounds.height - titleHeight - barHeight)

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

    /// Gives each hosting view its root once the window takes new parts,
    /// and the pane's while it is open or moving. No root takes the window's
    /// size: each part lays out at the frame the window gives it.
    private func applyRoots(_ parts: MacMainWindowParts) {
        if !rootsApplied {
            rootsApplied = true
            #if DEBUG
                recorder?.did(.windowRoots)
            #endif
            titleBar.rootView = root(parts.titleBar)
            content.rootView = root(
                parts.content.environment(\.motionClock, clock)
            )
            nowPlayingBar.rootView = root(parts.nowPlayingBar)
            // New roots are new content: the window measures both bars
            // again.
            titleHeight = nil
            nowPlayingHeight = nil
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
        hosted.installed(on: view)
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
            hosted: context.environment.hostedEnvironment,
            recorder: context.environment.motionRecorder
        )
    }
}
