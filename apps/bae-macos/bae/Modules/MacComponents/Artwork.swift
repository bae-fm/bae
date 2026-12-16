import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import OSLog
import SwiftUI

private let logger = Logger.bae("Artwork")

public struct Artwork: View {
    @CountsBody(Artwork.self)
    private var countsBody

    public enum Shadow {
        case tile
        case bar

        public var metrics: (blur: CGFloat, y: CGFloat) {
            switch self {
            case .tile: (14, 9)
            case .bar: (8, 4)
            }
        }
    }

    let content: ImageContent?
    var contentMode: ContentMode = .fill
    /// The points on a side the image decodes at, and the art's side unless
    /// it fills its width.
    let pointSize: CGFloat
    /// Whether the art stands as a square as wide as its parent makes it,
    /// whose frame can change without a new `pointSize`: a change of the
    /// width scales the decoded image and decodes nothing.
    let fillsWidth: Bool
    /// An enclosing view draws the crop when it passes nil.
    let cornerRadius: CGFloat?
    let ring: Bool
    let shadow: Shadow?
    let dimmed: Bool
    /// Whether the plain tile pulses while the picture downloads.
    let pulsesWhileLoading: Bool
    /// `.focused` for the picture the person looks at among the several its
    /// screen shows.
    let turn: BridgePictureTurn

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(\.displayScale)
    private var displayScale
    /// The last load's outcome and its content; a slot whose content has since
    /// changed reads as not loaded yet.
    @State
    private var lastLoad: SlotLoad
    /// How many times the person retried a failed load; part of the load's
    /// identity, so a retry restarts it.
    @State
    private var attempt = 0
    /// What the slot's load asks, which follows `turn` while it runs.
    @State
    private var imageTurn: ImageTurn

    public init(
        content: ImageContent?,
        contentMode: ContentMode = .fill,
        pointSize: CGFloat,
        fillsWidth: Bool = false,
        cornerRadius: CGFloat? = ThemeRadius.cover,
        ring: Bool = false,
        shadow: Shadow? = nil,
        dimmed: Bool = false,
        turn: BridgePictureTurn = .visible,
        pulsesWhileLoading: Bool = false
    ) {
        self.content = content
        self.contentMode = contentMode
        self.pointSize = pointSize
        self.fillsWidth = fillsWidth
        self.cornerRadius = cornerRadius
        self.ring = ring
        self.shadow = shadow
        self.dimmed = dimmed
        self.turn = turn
        self.pulsesWhileLoading = pulsesWhileLoading
        _imageTurn = State(initialValue: ImageTurn(turn))
        _lastLoad = State(
            initialValue: SlotLoad.starting(content)
        )
    }

    private var loadState: ImageLoadState {
        (lastLoad.content == content ? lastLoad : .starting(content)).state
    }

    public var body: some View {
        artwork
            .contentShape(Rectangle())
            .readTask(id: LoadRequest(content: content, attempt: attempt)) {
                await load()
            }
            .onChange(of: turn) { _, turn in
                imageTurn.set(turn)
            }
            .countsLayout(countsBody)
    }

    /// The art at its side: as wide as its parent makes it when it fills
    /// its width, `pointSize` when it draws its own crop, and as its
    /// enclosing view frames it otherwise.
    @ViewBuilder
    private var framedContent: some View {
        let content = contentView.overlay {
            Rectangle()
                .fill(Theme.background)
                .opacity(dimmed ? 1 - ThemeOpacity.dimmed : 0)
                .allowsHitTesting(false)
        }
        if fillsWidth {
            Color.clear
                .aspectRatio(1, contentMode: .fit)
                .overlay { content }
        }
        else if cornerRadius != nil {
            content.frame(width: pointSize, height: pointSize)
        }
        else {
            content
        }
    }

    @ViewBuilder
    private var shapedContent: some View {
        if let cornerRadius {
            framedContent
                .clipShape(
                    RoundedRectangle(
                        cornerRadius: cornerRadius,
                        style: .circular
                    )
                )
        }
        else {
            framedContent
        }
    }

    /// The space between an open album's ring and its art, and the ring's
    /// width.
    public static let ringGap: CGFloat = 4.5
    public static let ringWidth: CGFloat = 3

    private var artwork: some View {
        let radius = cornerRadius ?? 0
        let ringGap = Self.ringGap
        let ringWidth = Self.ringWidth
        let outset = ringGap + ringWidth / 2
        return
            shapedContent
            .background {
                // The cover's shadow below it, rasterized with a face the
                // cover hides (`ShadowedFace`), as a macOS window reverses a
                // layer shadow's vertical offset.
                if let shadow {
                    ShadowedFace(
                        cornerRadius: radius,
                        blur: shadow.metrics.blur,
                        offset: shadow.metrics.y,
                        fill: AnyShapeStyle(Theme.background)
                    )
                    .opacity(ring ? 0 : 1)
                }
            }
            .background {
                RoundedRectangle(cornerRadius: radius, style: .circular)
                    .inset(by: -ringGap)
                    .fill(Theme.background)
                    .opacity(ring ? 1 : 0)
            }
            .overlay {
                RoundedRectangle(cornerRadius: radius, style: .circular)
                    .inset(by: -outset)
                    .stroke(Theme.accent, lineWidth: ringWidth)
                    .opacity(ring ? 1 : 0)
                    .allowsHitTesting(false)
            }
    }

    /// A completed load wins; while pending, an already-decoded image comes
    /// straight from the store so the first frame after mount draws the art.
    private var displayedImage: NSImage? {
        switch loadState {
        case .loaded(let image):
            return image
        case .pending:
            guard let content else {
                return nil
            }
            return imageStore.cachedImage(
                content,
                pointSize: pointSize,
                displayScale: displayScale
            )?
            .image
        }
    }

    /// Drawn before a bitmap is available; nonzero so `aspectRatio` never sees
    /// 0/0.
    private static let emptyImage = NSImage(size: NSSize(width: 1, height: 1))

    private var contentView: some View {
        let image = displayedImage
        // The art view must exist from the first frame, since a view inserted
        // mid-animation snaps to its final position.
        // The placeholder is behind the art and takes its size, so fitted
        // art is as large as its picture and no larger, square until the
        // picture arrives.
        return Image(nsImage: image ?? Self.emptyImage)
            .resizable()
            .aspectRatio(contentMode: contentMode)
            // Without art the layer is only a stand-in; clicks reach the
            // placeholder beneath it, whose failed state is a button.
            .allowsHitTesting(image != nil)
            .background {
                placeholderView
                    .opacity(image == nil ? 1 : 0)
            }
    }

    @ViewBuilder
    private var placeholderView: some View {
        if case .pending(let reason) = loadState {
            ImagePlaceholderView(tile: placeholderTile(for: reason))
        }
    }

    private func placeholderTile(
        for reason: PlaceholderReason
    ) -> PlaceholderTile {
        switch reason {
        // A loading slot that already draws its cached picture runs no pulse
        // behind it.
        case .loading where pulsesWhileLoading && displayedImage == nil:
            .pulsing
        case .loading, .empty:
            .plain
        case .failed:
            .retry(pointSize: pointSize, action: { attempt += 1 })
        }
    }

    private func load() async {
        let requested = content
        if lastLoad.content != requested {
            lastLoad = .starting(requested)
        }
        else if case .pending(.failed) = lastLoad.state {
            lastLoad = .starting(requested)
        }
        guard let requested else {
            return
        }
        imageTurn.set(turn)
        await imageStore.presentImage(
            requested,
            pointSize: pointSize,
            displayScale: displayScale,
            turn: imageTurn
        ) { result in
            switch result {
            case .success(let image?):
                lastLoad = SlotLoad(
                    content: requested,
                    state: .loaded(image.image)
                )
            case .success(nil):
                lastLoad = SlotLoad(content: requested, state: .pending(.empty))
            case .failure(is CancellationError):
                break
            case .failure(let error):
                logger.warning(
                    """
                    Failed to load \
                    \(requested.description): \
                    \(String(reflecting: error))
                    """
                )
                lastLoad = SlotLoad(
                    content: requested,
                    state: .pending(.failed)
                )
            }
        }
    }
}

// periphery:ignore - a `.readTask(id:)` identity: compared, never read.
/// One load of a slot: the content, and which time of asking.
private struct LoadRequest: Equatable {
    let content: ImageContent?
    let attempt: Int
}

/// A load's outcome and the content it was for.
private struct SlotLoad {
    let content: ImageContent?
    let state: ImageLoadState

    /// A slot whose load has yet to answer; with no content, there is none to
    /// wait for.
    static func starting(_ content: ImageContent?) -> SlotLoad {
        SlotLoad(
            content: content,
            state: .pending(content == nil ? .empty : .loading)
        )
    }
}

enum ImageLoadState {
    case pending(PlaceholderReason)
    case loaded(NSImage)
}

enum PlaceholderReason {
    /// The picture's bytes are on their way.
    case loading
    /// There is no picture to draw.
    case empty
    case failed
}

/// What a slot draws while its load has no picture.
enum PlaceholderTile {
    /// The missing art's plain tile.
    case plain
    /// The plain tile, pulsing while the picture downloads.
    case pulsing
    /// A failed load's retry, in art of `pointSize` points, whose `action`
    /// asks for the load again.
    case retry(pointSize: CGFloat, action: () -> Void)
}

public struct ImagePlaceholderView: View {
    @CountsBody(ImagePlaceholderView.self)
    private var countsBody

    let tile: PlaceholderTile

    public var body: some View {
        placeholder
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var placeholder: some View {
        switch tile {
        case .plain:
            Rectangle().fill(Theme.missingArt)
        case .pulsing:
            PulsingTile()
        case .retry(let pointSize, let action):
            Button(action: action) {
                Theme.accentSoft
                    .overlay {
                        Image(systemName: "arrow.clockwise.circle.fill")
                            .font(Self.retryIconFont(pointSize: pointSize))
                            .foregroundStyle(Theme.accent)
                    }
                    .contentShape(Rectangle())
            }
            .buttonStyle(.accentPlain)
            .help(Self.retryHelp)
            .accessibilityLabel(Self.retryLabel)
        }
    }

    /// The retry's help text and its name for VoiceOver.
    public static var retryHelp: String {
        String(localized: "Could not load the image. Click to try again.")
    }
    public static var retryLabel: String {
        String(localized: "Try loading the image again")
    }

    /// Whether art of `pointSize` points draws its retry icon at the
    /// medium icon size, not the large.
    public static func usesCompactChrome(pointSize: CGFloat) -> Bool {
        pointSize < 56
    }

    private static func retryIconFont(pointSize: CGFloat) -> Font {
        (usesCompactChrome(pointSize: pointSize)
            ? ThemeIcon.medium : ThemeIcon.large)
            .font
    }
}

extension Artwork {
    /// A curated library image; a nil ref renders the default placeholder.
    public init(
        imageRef: BridgeImageRef?,
        contentMode: ContentMode = .fill,
        pointSize: CGFloat,
        fillsWidth: Bool = false,
        cornerRadius: CGFloat? = ThemeRadius.cover,
        ring: Bool = false,
        shadow: Shadow? = nil,
        dimmed: Bool = false
    ) {
        self.init(
            content: imageRef.map { .libraryImage($0) },
            contentMode: contentMode,
            pointSize: pointSize,
            fillsWidth: fillsWidth,
            cornerRadius: cornerRadius,
            ring: ring,
            shadow: shadow,
            dimmed: dimmed
        )
    }
}
