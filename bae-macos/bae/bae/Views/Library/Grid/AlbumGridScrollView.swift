import AppKit
import SwiftUI

/// The album grid's scroll view: an AppKit scroll view the grid owns, whose
/// document draws the slots (`AlbumGridDocumentView`), so that a change of
/// the rows and the scroll offset that goes with it reach the screen in one
/// layout pass.
struct AlbumGridScrollView: NSViewRepresentable {
    let viewport: AlbumGridViewport
    let input: AlbumGridInput

    func makeNSView(context: Context) -> AlbumGridNSScrollView {
        let scrollView = AlbumGridNSScrollView()
        let clock = context.environment.motionClock ?? MotionClock()
        let document = AlbumGridDocumentView(clock: clock)
        document.viewport = viewport
        document.autoresizingMask = [.width]
        scrollView.documentView = document
        if context.environment.motionClock == nil {
            clock.attach(to: scrollView)
        }
        scrollView.attach(viewport)
        return scrollView
    }

    func updateNSView(_ scrollView: AlbumGridNSScrollView, context: Context) {
        scrollView.onEscape = input.onEscape
        scrollView.document?.recorder = context.environment.motionRecorder
        scrollView.document?
            .take(input, hosted: context.environment.hostedEnvironment)
    }
}

/// The scroll view, which tells the viewport how the person scrolls it and
/// takes the keys the grid acts on.
final class AlbumGridNSScrollView: NSScrollView {
    private weak var viewport: AlbumGridViewport?
    private let observers = NotificationObservers()
    /// Handles the Esc key; returns whether it did.
    var onEscape: () -> Bool = { false }

    var document: AlbumGridDocumentView? {
        documentView as? AlbumGridDocumentView
    }

    init() {
        super.init(frame: .zero)
        hasVerticalScroller = true
        hasHorizontalScroller = false
        autohidesScrollers = true
        drawsBackground = false
        borderType = .noBorder
        automaticallyAdjustsContentInsets = false
        contentInsets = NSEdgeInsetsZero
        contentView.drawsBackground = false
        contentView.postsBoundsChangedNotifications = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var acceptsFirstResponder: Bool { true }

    override func keyDown(with event: NSEvent) {
        // Esc
        if event.keyCode == 53, onEscape() {
            return
        }
        super.keyDown(with: event)
    }

    override func layout() {
        // A change of the scroll view's size is a change of the visible
        // area: the document lays its slots out again in this pass.
        document?.needsLayout = true
        super.layout()
    }

    @MainActor
    func attach(_ viewport: AlbumGridViewport) {
        self.viewport = viewport
        viewport.attached()
        viewport.requestLayout = { [weak self] in
            self?.document?.needsLayout = true
        }
        viewport.beginMotion = { [weak self] kind in
            self?.document?.beginMotion(kind)
        }
        viewport.focus = { [weak self] in
            guard let self else { return }
            self.window?.makeFirstResponder(self)
        }
        viewport.armMotion = { [weak self] in
            self?.document?.armMotion()
        }
        let center = NotificationCenter.default
        observers.tokens = [
            center.addObserver(
                forName: NSView.boundsDidChangeNotification,
                object: contentView,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, let viewport = self.viewport else { return }
                    viewport.clipMoved(
                        to: self.contentView.bounds.origin.y,
                        in: self
                    )
                }
            },
            center.addObserver(
                forName: NSScrollView.willStartLiveScrollNotification,
                object: self,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    self?.viewport?.onPhase(.interacting)
                }
            },
            center.addObserver(
                forName: NSScrollView.didEndLiveScrollNotification,
                object: self,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.viewport?.onPhase(.idle) }
            },
        ]
    }

    override func scrollWheel(with event: NSEvent) {
        viewport?.onWheel()
        super.scrollWheel(with: event)
    }
}

/// Removes its notification observers once the scroll view is gone.
private final class NotificationObservers {
    var tokens: [NSObjectProtocol] = []

    deinit {
        tokens.forEach(NotificationCenter.default.removeObserver)
    }
}
