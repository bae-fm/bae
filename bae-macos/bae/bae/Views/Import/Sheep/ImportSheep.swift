import AppKit
import BaeKit
import QuartzCore
import SwiftUI

/// The sheep on the Import screen while it has no folders. Every few seconds
/// it plays one moment from `SheepSequence`, then rests: it gobbles a line of
/// releases from the left or the right, catches one falling from above,
/// breathes one in, bops to its music, or rolls on the spot. The loop and its
/// moments are the design's `ImportSheep`
/// (`design/system/components/ImportSheep/README.md`).
///
/// Its own view draws the sheep on a display link, so no SwiftUI view runs
/// while it plays.
///
/// `size` is the sheep's width; the drawing's box is wider and taller, to
/// leave room for the releases on their way in. `still` and Reduce Motion
/// show the sheep at rest with a cover beside it.
struct ImportSheep: View {
    let size: CGFloat
    var still = false

    @Environment(\.accessibilityReduceMotion)
    private var reduceMotion
    @Environment(\.clockNow)
    private var fixedNow

    var body: some View {
        SheepCanvas(
            motion: Motion(
                still: still,
                reduceMotion: reduceMotion,
                fixedNow: fixedNow
            )
        )
        .frame(
            width: (size * ImportSheepPainter.viewBox.width / SheepArt.box.width)
                .rounded(),
            height: (size * ImportSheepPainter.viewBox.height
                / SheepArt.box.width)
                .rounded()
        )
        .accessibilityHidden(true)
    }

    enum Motion {
        case playing
        case firstFrame
        case still

        init(still: Bool, reduceMotion: Bool, fixedNow: Date?) {
            if still {
                self = .still
            }
            else if fixedNow != nil {
                // The fixed clock holds the moving pose at the board's first
                // frame regardless of the capture Mac's Reduce Motion setting.
                self = .firstFrame
            }
            else {
                self = reduceMotion ? .still : .playing
            }
        }

        var isPaused: Bool { self != .playing }

        func painter(elapsed: TimeInterval) -> ImportSheepPainter {
            if self == .still {
                return ImportSheepPainter(moment: SheepSequence.still, time: 0)
            }
            let playing = SheepSequence.moment(at: isPaused ? 0 : elapsed)
            return ImportSheepPainter(
                moment: playing.moment,
                time: playing.time
            )
        }
    }
}

/// SwiftUI's place for the sheep: it hands the view whether the sheep plays
/// and the accent it draws with, never a time.
private struct SheepCanvas: NSViewRepresentable {
    let motion: ImportSheep.Motion
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    func makeNSView(context: Context) -> SheepNSView {
        let view = SheepNSView()
        take(into: view)
        return view
    }

    func updateNSView(_ view: SheepNSView, context: Context) {
        #if DEBUG
            context.environment.motionRecorder?.did(.sheepInput)
        #endif
        take(into: view)
    }

    private func take(into view: SheepNSView) {
        view.accent = accent.color(in: colorScheme)
        view.motion = motion
    }
}

/// Draws the sheep in its own pass, on its window's display link while it
/// plays: each frame draws the sheep at the time since the view appeared.
final class SheepNSView: NSView {
    override var isFlipped: Bool { true }

    /// When the view appeared, on `CACurrentMediaTime`'s clock.
    let started = CACurrentMediaTime()
    private var now = CACurrentMediaTime()
    private var link: CADisplayLink?
    private lazy var ticker = FrameTicker { [weak self] time in
        self?.show(at: time)
    }
    #if DEBUG
        /// How many times the view drew, which a test reads.
        private(set) var drawn = 0
    #endif
    var accent = Color.accentColor

    var motion = ImportSheep.Motion.playing {
        didSet {
            needsDisplay = true
            follow()
        }
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        follow()
    }

    /// Draws the sheep as it is at `time`, on `CACurrentMediaTime`'s clock. A
    /// test in a window past every display runs its frames itself.
    func show(at time: CFTimeInterval) {
        now = time
        needsDisplay = true
    }

    /// Runs a display link while the sheep plays and the view is in a window.
    private func follow() {
        if motion.isPaused || window == nil {
            link?.invalidate()
            link = nil
        }
        else if link == nil {
            let link = displayLink(
                target: ticker,
                selector: #selector(FrameTicker.frame(_:))
            )
            link.add(to: .main, forMode: .common)
            self.link = link
        }
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else {
            preconditionFailure("AppKit draws a view in a graphics context")
        }
        #if DEBUG
            drawn += 1
        #endif
        effectiveAppearance.performAsCurrentDrawingAppearance {
            motion.painter(elapsed: now - started)
                .draw(into: context, size: bounds.size, accent: accent)
        }
    }
}
