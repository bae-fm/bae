import AlbumGrid
import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import OSLog
import PlaybackPanes
import SwiftUI

private let layoutLogger = Logger.bae("MacMainWindowLayout")

/// The main window's parts as AppKit lays them out: the title bar across the
/// top, the active section and the docked side pane side by side under it,
/// and the now playing bar along the bottom, each in a hosting view. The
/// section is at the pane's leading side, so from right to left the pane is at
/// the window's left.
///
/// A toggle of the side pane lays the window out once, for where the pane
/// ends, and plays the pane's motion as a Core Animation spring of the pane's
/// layer. While it runs, a press goes to what is drawn under the pointer
/// (`hitTest`). The window tells the section's views about the toggle through
/// its `SidePaneMotion`, and a view that moves with the pane on the
/// compositor, such as the album grid, adds its own springs on the same spring
/// and begin time. A section that SwiftUI draws cannot do that, so the window
/// sets its width on each frame of the slide, from where the pane's layer
/// stands. The window measures the title bar and the now playing bar only when
/// a bar reports that its content's size changed, so no frame of a motion lays
/// them out to measure them. While the system reduces motion, a toggle starts
/// no motion: its one layout puts every part at its place.
final class MacMainWindowLayoutView: NSView {
    override var isFlipped: Bool { true }

    let motion = SidePaneMotion()
    private let fills = SlideFills()
    /// Where the window's fills report a bug in their own bookkeeping.
    var bugReporter: (any BridgeBugReporter)? {
        get { fills.bugReporter }
        set { fills.bugReporter = newValue }
    }
    private let titleBar = ResizeReportingHostingView()
    let content = NSHostingView<AnyView>.intrinsic()
    let sidePane = NSHostingView<AnyView>.intrinsic()
    private let nowPlayingBar = ResizeReportingHostingView()
    /// Each bar's height as the window last measured it, nil once the bar
    /// reports a new size.
    private var titleHeight: CGFloat?
    private var nowPlayingHeight: CGFloat?

    private var parts: MacMainWindowParts?
    private var hosted: HostedEnvironment?
    /// The window's recorder of motion, when a test made one.
    private var recorder: MotionRecorderHandle?
    #if DEBUG
        /// When the springs of the pane's last toggle began, for the recorder.
        private var paneBegin: SpringBegin?
    #endif
    /// Reads whether the side pane is open, or opening.
    private var showsSidePane: () -> Bool = { false }
    /// Whether the system reduces motion, which the next toggle of the side
    /// pane reads.
    var reducesMotion = false
    /// Whether the window follows the next change of `showsSidePane`.
    private var followsSidePane = false
    /// Whether the side pane is open, or opening, as the last layout read it.
    private var sidePaneShown = false
    /// Whether the pane was open, or opening, at the last layout; nil before
    /// the first.
    private var laidOutShown: Bool?
    /// Whether the section follows the pane's layer frame by frame in the
    /// slide that runs: decided when the slide starts, by whether the content
    /// area has a view that moves on the compositor, so a section that
    /// mounts mid-slide does not change how the slide runs.
    private var slideFollows = false
    /// The display link that sets the section's width on each frame of the
    /// slide, while a section that is not on the compositor needs it.
    private var follower: (link: CADisplayLink, target: LinkTarget)?
    /// Whether the hosting views have the roots of the parts the window took
    /// last.
    private var rootsApplied = false
    private var appliedPaneMounted: Bool?
    /// The display link whose first frame mounts the content of the pane
    /// that opens from closed, while the pane waits for it.
    private var paneMountWait: (link: CADisplayLink, target: LinkTarget)?

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        fills.host = self
        sidePane.wantsLayer = true
        // The accessibility tree reads the title bar, the section, the side
        // pane, then the bar, as the boards do.
        for part in [titleBar, content, sidePane, nowPlayingBar] {
            addSubview(part)
        }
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

    /// Takes the parts, what reads whether the side pane is open, and the
    /// colours the window draws itself. The window reads the pane's state in
    /// its own layout, so that a toggle gives no hosting view a new root: a
    /// change of the pane takes effect in the next layout.
    func take(
        _ parts: MacMainWindowParts,
        showSidePane: @escaping () -> Bool,
        colors: MacMainWindowColors,
        hosted: HostedEnvironment,
        recorder: MotionRecorderHandle?
    ) {
        // Key window changes can deliver the same parts again. The hosting
        // views follow focus themselves, without replacing their roots.
        if self.parts !== parts || !hosted.installsTheSame(as: self.hosted) {
            rootsApplied = false
            appliedPaneMounted = nil
        }
        self.parts = parts
        self.hosted = hosted
        self.recorder = recorder
        #if DEBUG
            fills.recorder = recorder
        #endif
        showsSidePane = showSidePane
        followsSidePane = false
        layer?.backgroundColor = colors.page
        sidePane.layer?.backgroundColor = colors.pane
        needsLayout = true
    }

    // MARK: Layout

    /// Reads whether the side pane is open, and lays the window out again
    /// on the next change of it.
    private func readSidePane() -> Bool {
        guard !followsSidePane else { return showsSidePane() }
        followsSidePane = true
        return withObservationTracking(showsSidePane) { [weak self] in
            // The pane's state changes on the main thread, and this runs
            // before it does: the layout it asks for reads the new state.
            MainActor.assumeIsolated {
                self?.followsSidePane = false
                self?.needsLayout = true
            }
        }
    }

    override func layout() {
        super.layout()
        guard let parts, let hosted else { return }
        sidePaneShown = readSidePane()
        let toggled = laidOutShown.map { $0 != sidePaneShown } ?? false
        laidOutShown = sidePaneShown
        let slides = toggled && !reducesMotion
        if slides {
            motion.toggled()
            slideFollows = !motion.contentMovesOnCompositor
        }
        applyRoots(parts, slidesOpen: slides && sidePaneShown)
        let width = bounds.width
        let titleHeight = titleHeight ?? titleBar.fittingSize.height
        self.titleHeight = titleHeight
        let barHeight =
            nowPlayingHeight ?? nowPlayingBar.fittingSize.height
        nowPlayingHeight = barHeight
        let middleHeight = max(0, bounds.height - titleHeight - barHeight)

        // The window lays out for where the pane ends, counting x from its
        // leading edge. A section that is not on the compositor follows the
        // pane's layer frame by frame.
        let direction = hosted.layoutDirection
        let paneStart =
            sidePaneShown ? width - MacSidePaneLayout.width : width
        let follows = motion.isMoving && slideFollows
        let contentWidth =
            follows
            ? min(width, direction.placed(shownPaneFrame, inWidth: width).minX)
            : paneStart
        func middle(x: CGFloat, width partWidth: CGFloat) -> CGRect {
            direction.placed(
                CGRect(
                    x: x,
                    y: titleHeight,
                    width: partWidth,
                    height: middleHeight
                ),
                inWidth: width
            )
        }
        let paneFrame = middle(x: paneStart, width: MacSidePaneLayout.width)
        let wasPaneX = sidePane.frame.minX
        let finalFills =
            slides && follows
            ? measureFills(contentFrame: middle(x: 0, width: paneStart)) : nil

        titleBar.frame = CGRect(x: 0, y: 0, width: width, height: titleHeight)
        content.frame = middle(x: 0, width: contentWidth)
        sidePane.frame = paneFrame
        nowPlayingBar.frame = CGRect(
            x: 0,
            y: bounds.height - barHeight,
            width: width,
            height: barHeight
        )
        // The hosting views lay their SwiftUI roots out at their new sizes
        // before the next commit, which begins the springs however long the
        // layout takes.
        for part in [sidePane, titleBar, nowPlayingBar, content] {
            part.layoutSubtreeIfNeeded()
        }
        if slides {
            movePane(from: wasPaneX, to: paneFrame.minX)
            slideFills(to: finalFills)
        }
        fills.resync()
        follow(follows)
    }

    /// Plays the pane's motion from its place before the toggle: an
    /// additive spring on the pane's layer, which begins when Core Animation
    /// commits the window's layout, with the springs of the section's views,
    /// in a transaction whose completion ends the spring.
    private func movePane(from wasPaneX: CGFloat, to paneX: CGFloat) {
        let key = "side pane \(motion.serial)"
        let layer = paneLayer(for: "slide the side pane")
        commitCountedTransaction {
            layer?
                .addSpring(
                    SidePaneSpring.spring,
                    of: "position",
                    by: .point(CGPoint(x: wasPaneX - paneX, y: 0)),
                    begin: nil,
                    key: key
                )
        } completion: { [weak self] in
            self?.paneSpringEnded()
        }
        #if DEBUG
            paneBegin = layer.map(recordPaneBegin)
        #endif
    }

    /// One of the pane's springs has ended; once none is left the pane is at
    /// rest: a closed pane unmounts, and the section takes its width.
    private func paneSpringEnded() {
        motion.springEnded()
        guard !motion.isMoving else { return }
        if slideFollows || !sidePaneShown {
            needsLayout = true
            layoutSubtreeIfNeeded()
        }
        fills.settle()
    }

    /// Gives each hosting view its root once the window takes new parts,
    /// and the pane's while it is open or moving. A pane that `slidesOpen`
    /// from closed mounts its content on the display's first frame
    /// after the layout that starts the slide, which the window has sent to
    /// the screen by then, so that the slide's first frame waits for no
    /// mount: the pane slides in as its surface until then. No root takes the
    /// window's size: each part lays out at the frame the window gives it.
    private func applyRoots(_ parts: MacMainWindowParts, slidesOpen: Bool) {
        if !rootsApplied {
            rootsApplied = true
            #if DEBUG
                recorder?.did(.windowRoots)
            #endif
            titleBar.rootView = root(parts.titleBar)
            content.rootView = root(
                parts.content
                    .environment(\.sidePaneMotion, motion)
                    .environment(\.slideFills, fills)
            )
            nowPlayingBar.rootView = root(parts.nowPlayingBar)
        }
        let paneShows = sidePaneShown || motion.isMoving
        if slidesOpen, appliedPaneMounted != true, paneMountWait == nil {
            // The run loop commits this layout before it waits, and calls the
            // link only after it waits.
            let target = LinkTarget { [weak self] _ in self?.slideShown() }
            let link = displayLink(
                target: target,
                selector: #selector(LinkTarget.tick)
            )
            link.add(to: .main, forMode: .common)
            paneMountWait = (link, target)
        }
        let paneMounted = paneShows && paneMountWait == nil
        if appliedPaneMounted != paneMounted {
            appliedPaneMounted = paneMounted
            sidePane.rootView =
                paneMounted ? root(parts.sidePane) : AnyView(EmptyView())
            #if DEBUG
                if paneMounted { recorder?.pane(.contentMounted) }
            #endif
        }
        sidePane.isHidden = !paneShows
    }

    /// Lets go of the parts once SwiftUI has dismantled the window's layout.
    /// SwiftUI resets what a dismantled view's hosting views show, and would
    /// build each root again before AppKit takes the view out of its window.
    fileprivate func dismantle() {
        parts = nil
        paneMountWait?.link.invalidate()
        paneMountWait = nil
        follow(false)
        for part in [titleBar, content, sidePane, nowPlayingBar] {
            part.rootView = AnyView(EmptyView())
        }
    }

    /// The display has come to the frame after the one that starts the
    /// pane's slide: the pane's content mounts in the next layout.
    private func slideShown() {
        paneMountWait?.link.invalidate()
        paneMountWait = nil
        #if DEBUG
            recorder?.pane(.slideShown)
        #endif
        needsLayout = true
    }

    private func root(_ view: some View) -> AnyView {
        hosted.installed(on: view)
    }

    /// The target of one of the window's display links, which runs
    /// `action` on each of the link's frames.
    @MainActor
    private final class LinkTarget: NSObject {
        let action: (CADisplayLink) -> Void

        init(_ action: @escaping (CADisplayLink) -> Void) {
            self.action = action
        }

        @objc
        func tick(_ link: CADisplayLink) {
            action(link)
        }
    }
}

// MARK: Presses during a slide

extension MacMainWindowLayoutView {
    /// While the pane slides, the pane and the section have the frames the
    /// slide ends at, and the screen draws them on the way there, so a press
    /// between the bars goes to what is drawn under the pointer. Where the
    /// pane is drawn, an opening pane takes it, and a closing one takes it and
    /// does nothing. Elsewhere the section takes it: a view that moves on the
    /// compositor answers for itself, because it can draw outside the
    /// section's frame.
    override func hitTest(_ point: NSPoint) -> NSView? {
        guard motion.isMoving else { return super.hitTest(point) }
        let here = convert(point, from: superview)
        guard bounds.contains(here), here.y >= titleBar.frame.maxY,
            here.y < nowPlayingBar.frame.minY
        else { return super.hitTest(point) }
        let pane = shownPaneFrame
        if (pane.minX..<pane.maxX).contains(here.x) {
            return sidePaneShown ? super.hitTest(point) : self
        }
        if !slideFollows {
            for view in motion.compositorViews {
                if let hit = view.hitTest(convert(here, to: view.superview)) {
                    return hit
                }
            }
        }
        return content.hitTest(here) ?? self
    }

    /// The window's own view takes a press while the pane slides, on a
    /// closing pane or where the section draws nothing, and does nothing with
    /// it.
    override func mouseDown(with event: NSEvent) {
        guard !motion.isMoving else { return }
        super.mouseDown(with: event)
    }
}

// MARK: The pane's layer

extension MacMainWindowLayoutView {
    /// Where the pane stands now on the screen: its layer as the pane's
    /// springs have moved it.
    private var shownPaneFrame: CGRect {
        guard let layer = paneLayer(for: "place the section beside the pane")
        else { return sidePane.frame }
        guard let shown = layer.presentation() else {
            layoutLogger.debug(
                "The side pane's layer is not on the screen yet; it stands at its frame"
            )
            return sidePane.frame
        }
        return shown.frame
    }

    /// The pane's backing layer, which the window asks for as it is made. A
    /// pane without one is a bug, which the window reports.
    private func paneLayer(for operation: String) -> CALayer? {
        guard let layer = sidePane.layer else {
            layoutLogger.reportBug(
                operation: operation,
                detail: "the side pane has no backing layer",
                to: bugReporter
            )
            return nil
        }
        return layer
    }
}

// MARK: Following

extension MacMainWindowLayoutView {
    /// Runs the display link that lays the window out on each frame while
    /// `follows`, and stops it otherwise.
    private func follow(_ follows: Bool) {
        if follows, follower == nil {
            let target = LinkTarget { [weak self] link in
                self?.tick(frame: link.targetTimestamp - link.timestamp)
            }
            let link = displayLink(
                target: target,
                selector: #selector(LinkTarget.tick)
            )
            link.add(to: .main, forMode: .common)
            follower = (link, target)
        }
        else if !follows, let running = follower {
            running.link.invalidate()
            follower = nil
        }
    }

    fileprivate func tick(frame: CFTimeInterval) {
        #if DEBUG
            let began = CACurrentMediaTime()
            defer { recorder?.tick(began: began, frame: frame) }
        #endif
        needsLayout = true
        layoutSubtreeIfNeeded()
    }
}

/// The colours the main window draws itself, under its parts.
struct MacMainWindowColors {
    /// The page's colour, which shows in the space the side pane has still
    /// to cover while it opens.
    let page: CGColor
    /// The side pane's surface, which the pane shows before its content
    /// mounts.
    let pane: CGColor
}

/// One set of roots from a run of the main window's body. The layout
/// recognizes that set by identity when its environment changes.
final class MacMainWindowParts {
    let titleBar: AnyView
    let content: AnyView
    let sidePane: AnyView
    let nowPlayingBar: AnyView

    init(
        titleBar: AnyView,
        content: AnyView,
        sidePane: AnyView,
        nowPlayingBar: AnyView
    ) {
        self.titleBar = titleBar
        self.content = content
        self.sidePane = sidePane
        self.nowPlayingBar = nowPlayingBar
    }
}

/// The main window's layout in AppKit (`MacMainWindowLayoutView`).
struct MacMainWindowLayout: NSViewRepresentable {
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion

    /// Reads whether the side pane is open, which the window's own layout
    /// follows.
    let showSidePane: () -> Bool
    let parts: MacMainWindowParts

    func makeNSView(context: Context) -> MacMainWindowLayoutView {
        MacMainWindowLayoutView()
    }

    func updateNSView(
        _ view: MacMainWindowLayoutView,
        context: Context
    ) {
        view.bugReporter = bugReports
        view.reducesMotion = reducesMotion
        view.take(
            parts,
            showSidePane: showSidePane,
            colors: MacMainWindowColors(
                page: Theme.background.resolve(in: context.environment)
                    .resolve(in: context.environment).cgColor,
                pane: Theme.surface.resolve(in: context.environment)
                    .resolve(in: context.environment).cgColor
            ),
            hosted: context.environment.hostedEnvironment,
            recorder: context.environment.motionRecorder
        )
    }

    static func dismantleNSView(
        _ view: MacMainWindowLayoutView,
        coordinator _: ()
    ) {
        view.dismantle()
    }
}

/// The section's fills, which slide with the pane.
extension MacMainWindowLayoutView {
    /// Where the section's fills stand once the pane has stopped, read from
    /// one layout of the section in `contentFrame`, its final frame. A
    /// section that SwiftUI draws follows the pane frame by frame, and its
    /// fills move on the pane's spring from where they stand to there.
    fileprivate func measureFills(contentFrame: CGRect) -> [ObjectIdentifier:
        CGRect]
    {
        fills.measure {
            content.frame = contentFrame
            content.layoutSubtreeIfNeeded()
        }
    }

    /// Moves the section's fills to `final` on the pane's spring, which begins
    /// with the pane's; a section on the compositor has none.
    fileprivate func slideFills(to final: [ObjectIdentifier: CGRect]?) {
        guard let final else { return }
        #if DEBUG
            if let paneBegin {
                recorder?.fillsSlid(count: final.count, begin: paneBegin)
            }
        #endif
        fills.slide(
            to: final,
            spring: SidePaneSpring.spring,
            key: "side pane fill \(motion.serial)"
        )
    }
}

#if DEBUG
    extension MacMainWindowLayoutView {
        /// Reads when the pane's spring, which `layer` has, began, and tells
        /// the recorder.
        fileprivate func recordPaneBegin(in layer: CALayer) -> SpringBegin {
            let begin = SpringBegin(in: layer)
            begin.whenKnown { [weak self] time in
                self?.recorder?.paneBegan(at: time)
                UiTestEvent.sidePaneMoved.emit(to: self?.recorder)
            }
            return begin
        }
    }
#endif
