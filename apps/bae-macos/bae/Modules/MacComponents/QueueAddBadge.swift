import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitStore
import BaeKitViews
import Combine
import SwiftUI

public struct QueueAddBadgeStyle {
    fileprivate let fill: Color
    fileprivate let offset: CGSize

    public init(fill: Color, offset: CGSize) {
        self.fill = fill
        self.offset = offset
    }
}

/// The count of the tracks just added to the queue, which pops in over its
/// control and pops out again 1400 ms later.
public struct QueueAddBadge: View {
    @CountsBody(QueueAddBadge.self)
    private var countsBody

    private let events: AnyPublisher<Int, Never>
    private let style: QueueAddBadgeStyle

    @Environment(\.debounceClock)
    private var clock

    @State
    private var displayedCount: Int?
    /// The wait that the last add started, at whose end the badge goes.
    @State
    private var hiding = CancellableTaskSlot()

    public init(
        events: AnyPublisher<Int, Never>,
        style: QueueAddBadgeStyle
    ) {
        self.events = events
        self.style = style
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        QueueAddBadgeLayer(count: displayedCount, fill: style.fill)
            .offset(style.offset)
            .allowsHitTesting(false)
            .onReceive(events) { count in show(count) }
            .onDisappear {
                hiding.cancel()
                displayedCount = nil
            }
    }

    private func show(_ count: Int) {
        displayedCount = count
        hiding.replace(task: {
            // Apart, so that the wait is no part of the command that reported
            // the add, which would otherwise count as running until the wait
            // ends.
            UnansweredCommand.apart {
                Task {
                    do {
                        try await clock.sleep(for: .milliseconds(1400))
                    }
                    catch {
                        // A newer add, or the badge leaving the window, ended
                        // the wait.
                        return
                    }
                    // A newer add can arrive after the sleep ends and before
                    // this task runs again.
                    guard !Task.isCancelled else { return }
                    displayedCount = nil
                }
            }
        })
    }
}

/// The badge of `count` tracks, or none, as a picture that Core Animation
/// pops in and out.
private struct QueueAddBadgeLayer: NSViewRepresentable {
    let count: Int?
    let fill: Color

    func makeNSView(context _: Context) -> QueueAddBadgeNSView {
        QueueAddBadgeNSView()
    }

    func updateNSView(_ view: QueueAddBadgeNSView, context: Context) {
        guard let count else {
            view.hide()
            return
        }
        let renderer = ImageRenderer(
            content: badge(count)
                .transformEnvironment(\.self) { $0 = context.environment }
        )
        renderer.scale = context.environment.displayScale
        guard let image = renderer.nsImage else {
            preconditionFailure(
                "ImageRenderer made no image for the badge of \(count) at scale \(renderer.scale)"
            )
        }
        view.show(
            image,
            scale: renderer.scale,
            count: count.formatted(
                .number.locale(context.environment.locale)
            )
        )
    }

    /// The last badge's size, which it keeps while it pops out.
    func sizeThatFits(
        _: ProposedViewSize,
        nsView view: QueueAddBadgeNSView,
        context _: Context
    ) -> CGSize? {
        view.size
    }

    private func badge(_ count: Int) -> some View {
        HStack(spacing: ThemeSpace.hairline) {
            Image(systemName: "plus")
                .themeIcon(.badge)
            Text(count, format: .number)
        }
        .themeText(.chip)
        .foregroundStyle(Theme.onFill)
        .lineLimit(1)
        .fixedSize()
        .padding(.horizontal, ThemeSpace.compact)
        .padding(.vertical, ThemeSpace.line)
        .background(
            Capsule(style: .continuous)
                .fill(fill)
        )
    }
}

/// The badge's picture in a layer, which pops in on a spring and pops out in
/// 200 ms, the render server playing both, so the app lays out nothing for
/// each frame. While it shows, VoiceOver reads its count.
private final class QueueAddBadgeNSView: NSView {
    private static let popKey = "pop"
    /// How small the badge is where it pops in from and out to.
    private static let smallest: CGFloat = 0.6

    private let picture: CALayer = StillLayer.make()
    private(set) var size = CGSize.zero

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        picture.opacity = 0
        layer?.addSublayer(picture)
        setAccessibilityElement(false)
        setAccessibilityRole(.staticText)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func layout() {
        super.layout()
        picture.frame = bounds
    }

    func show(_ image: NSImage, scale: CGFloat, count: String) {
        picture.contentsScale = scale
        picture.contents = image.layerContents(forContentsScale: scale)
        size = image.size
        invalidateIntrinsicContentSize()
        setAccessibilityValue(count)
        guard !isAccessibilityElement() else { return }
        setAccessibilityElement(true)
        pop(
            to: 1,
            animating: Spring(response: 0.3, dampingRatio: 0.6)
                .animation(of:)
        )
    }

    func hide() {
        guard isAccessibilityElement() else { return }
        setAccessibilityElement(false)
        pop(to: 0) { keyPath in
            let animation = CABasicAnimation(keyPath: keyPath)
            animation.duration = 0.2
            animation.timingFunction = CAMediaTimingFunction(name: .easeIn)
            return animation
        }
    }

    /// One animation of the pop: the property it animates and its two ends.
    private struct Pop {
        let key: String
        let from: CGFloat
        let to: CGFloat
    }

    /// Fades the picture to `opacity`, 0 or 1, growing it to its size as it
    /// appears and shrinking it as it goes.
    private func pop(
        to opacity: Float,
        animating: (String) -> CABasicAnimation
    ) {
        let small = Self.smallest
        let ends = [
            Pop(
                key: "opacity",
                from: CGFloat(1 - opacity),
                to: CGFloat(opacity)
            ),
            Pop(
                key: "transform.scale",
                from: opacity == 1 ? small : 1,
                to: opacity == 1 ? 1 : small
            ),
        ]
        picture.opacity = opacity
        for end in ends {
            let animation = animating(end.key)
            animation.fromValue = end.from
            animation.toValue = end.to
            // A badge that pops out stays small, unseen, until the next one.
            animation.fillMode = .forwards
            picture.add(animation, forKey: "\(Self.popKey).\(end.key)")
        }
    }
}
