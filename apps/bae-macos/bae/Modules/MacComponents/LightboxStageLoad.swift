import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import SwiftUI

/// Loads the lightbox's image for the stage's size and display scale. The size
/// changes on each frame of a window's live resize, so AppKit's layout reads it
/// and no view code runs for it.
struct LightboxStageLoad: NSViewRepresentable {
    let image: ImageContent
    /// Which time of asking for the image this is.
    let attempt: Int
    let load: LightboxImageLoad
    let images: ImageStore
    let displayScale: CGFloat
    let bugReporter: any BridgeBugReporter

    func makeNSView(context _: Context) -> LightboxStageLoadNSView {
        LightboxStageLoadNSView()
    }

    func updateNSView(_ view: LightboxStageLoadNSView, context _: Context) {
        view.show(self)
    }

    static func dismantleNSView(
        _ view: LightboxStageLoadNSView,
        coordinator _: ()
    ) {
        view.stop()
    }
}

/// A view as large as the stage, which starts a load for each image, slot and
/// time of asking, in place of the one before. A click passes through it.
final class LightboxStageLoadNSView: NSView {
    private var stage: LightboxStageLoad?
    private var asked: LoadRequest?
    private let loading = CancellableTaskSlot()

    init() {
        super.init(frame: .zero)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    func show(_ stage: LightboxStageLoad) {
        self.stage = stage
        loadForSize()
    }

    override func layout() {
        super.layout()
        loadForSize()
    }

    func stop() {
        loading.cancel()
    }

    private func loadForSize() {
        guard let stage, bounds.width > 0, bounds.height > 0 else { return }
        let request = LoadRequest(
            content: stage.image,
            slot: ImageSlot(
                pointSize: max(bounds.width, bounds.height),
                fit: .contain,
                displayScale: stage.displayScale
            ),
            attempt: stage.attempt
        )
        guard request != asked else { return }
        asked = request
        // The ask counts from here, before the task runs.
        let ask = stage.images.ask()
        loading.replace {
            guard !Task.isCancelled else { return }
            await stage.load.load(
                stage.image,
                from: stage.images,
                slot: request.slot,
                ask: ask,
                bugReporter: stage.bugReporter
            )
        }
    }
}
