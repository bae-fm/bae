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

    public enum Shadow: Equatable, Sendable {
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
    let contentMode: ContentMode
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
    /// What VoiceOver calls the picture, an image of its own beside a failed
    /// load's Retry. A slot with no name or no content has no such image.
    let name: Text?

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(\.displayScale)
    private var displayScale
    /// What the slot's picture view draws, which a load hands its picture
    /// to: a picture's arrival changes no state this body reads.
    @State
    private var face = ArtworkFace()
    /// The content whose last load failed, which shows the retry tile.
    @State
    private var failed: ImageContent?
    /// The load's answer, kept only by a slot whose layout reads it: fitted
    /// art takes its picture's shape, and a pulsing tile stops once the load
    /// answers.
    @State
    private var laidOutAnswer: LaidOutAnswer?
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
        pulsesWhileLoading: Bool = false,
        name: Text? = nil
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
        self.name = name
        _imageTurn = State(initialValue: ImageTurn(turn))
    }

    /// Whether the slot's layout reads its load's answer.
    private var readsAnswer: Bool {
        contentMode == .fit || pulsesWhileLoading
    }

    public var body: some View {
        artwork
            .contentShape(Rectangle())
            .readTaskOnAppearance(
                id: LoadRequest(content: content, slot: slot, attempt: attempt)
            ) {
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
                // The cover's shadow below it, thrown by a face that the
                // cover hides.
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

    /// The store's decoded picture of the content at the slot's size, so
    /// the first frame after mount draws the art.
    private var cachedPicture: NSImage? {
        guard let content else {
            return nil
        }
        return imageStore.cachedImage(
            content,
            slot: slot
        )?
        .image
    }

    /// The width over the height of the fitted picture: the load's answer,
    /// else the cached picture, else a square until the picture arrives.
    private func fittedAspect(cached: NSImage?) -> CGFloat {
        if let laidOutAnswer, laidOutAnswer.content == content {
            return laidOutAnswer.aspect ?? 1
        }
        return cached.map(LaidOutAnswer.aspect(of:)) ?? 1
    }

    @ViewBuilder
    private var contentView: some View {
        let cached = cachedPicture
        if contentMode == .fit {
            // Fitted art is as large as its picture and no larger, square
            // until the picture arrives.
            framedPicture(
                Color.clear.aspectRatio(
                    fittedAspect(cached: cached),
                    contentMode: .fit
                ),
                cached: cached
            )
        }
        else {
            framedPicture(Color.clear, cached: cached)
        }
    }

    /// The picture view over `base`, which takes the slot's size, so the
    /// picture view answers only its placement. The picture view exists from
    /// the first frame, since a view inserted mid-animation snaps to its
    /// final position.
    private func framedPicture(
        _ base: some View,
        cached: NSImage?
    ) -> some View {
        base
            .overlay { picture(cached: cached) }
            .overlay { placeholderView(cached: cached) }
    }

    /// The picture view, which VoiceOver reads by the slot's `name`.
    @ViewBuilder
    private func picture(cached: NSImage?) -> some View {
        let picture = ArtworkPicture(
            face: face,
            content: content,
            cached: cached,
            contentMode: contentMode
        )
        if let name {
            picture
                .accessibilityElement()
                .accessibilityLabel(name)
                .accessibilityAddTraits(.isImage)
                .accessibilityHidden(content == nil)
        }
        else {
            picture
        }
    }

    /// The retry tile of a failed load, and the pulse of a slot that pulses
    /// while its picture downloads.
    @ViewBuilder
    private func placeholderView(cached: NSImage?) -> some View {
        if let content, failed == content {
            ImagePlaceholderView(
                tile: .retry(pointSize: pointSize, action: { retry() })
            )
        }
        // A slot that already draws its cached picture runs no pulse.
        else if pulsesWhileLoading, content != nil, cached == nil,
            laidOutAnswer?.content != content
        {
            ImagePlaceholderView(tile: .pulsing)
        }
    }
}

extension Artwork {
    private func load() async {
        guard let requested = content else {
            return
        }
        // A retry draws the plain tile while it asks again.
        if failed == requested {
            failed = nil
        }
        imageTurn.set(turn)
        await imageStore.presentImage(
            requested,
            slot: slot,
            turn: imageTurn
        ) { result in
            switch result {
            case .success(let image):
                answer(image?.image, of: requested)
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
                face.answer(nil, of: requested)
                failed = requested
            }
        }
    }

    /// Hands the load's `picture` of `requested` to the slot's picture view,
    /// and to this body only when the slot's layout reads it.
    private func answer(_ picture: NSImage?, of requested: ImageContent) {
        face.answer(picture, of: requested)
        guard readsAnswer else {
            return
        }
        let answer = LaidOutAnswer(
            content: requested,
            aspect: picture.map(LaidOutAnswer.aspect(of:))
        )
        if laidOutAnswer != answer {
            laidOutAnswer = answer
        }
    }

    /// Takes the retry tile away and asks for the picture again, in the one
    /// change the click makes.
    private func retry() {
        failed = nil
        attempt += 1
    }

    /// The slot the view draws the art in: filled art crops a picture that is
    /// not square.
    private var slot: ImageSlot {
        ImageSlot(
            pointSize: pointSize,
            fit: contentMode == .fill ? .cover : .contain,
            displayScale: displayScale
        )
    }
}

extension Artwork: Equatable {
    /// Compare the slot's inputs. SwiftUI keeps the face and load priority
    /// in state when a parent supplies the same art again.
    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.content == rhs.content && lhs.contentMode == rhs.contentMode
            && lhs.pointSize == rhs.pointSize
            && lhs.fillsWidth == rhs.fillsWidth
            && lhs.cornerRadius == rhs.cornerRadius && lhs.ring == rhs.ring
            && lhs.shadow == rhs.shadow && lhs.dimmed == rhs.dimmed
            && lhs.pulsesWhileLoading == rhs.pulsesWhileLoading
            && lhs.turn == rhs.turn && lhs.name == rhs.name
    }
}

// periphery:ignore - a load's identity, whose content and attempt are only
// compared.
/// One load of a slot: the content, the size and display scale it decodes
/// for, and which time of asking.
struct LoadRequest: Equatable {
    let content: ImageContent?
    let slot: ImageSlot
    let attempt: Int
}

/// A load's answer as a slot's layout reads it: the content it answered for,
/// and its picture's width over its height, nil when it found no picture.
private struct LaidOutAnswer: Equatable {
    let content: ImageContent
    let aspect: CGFloat?

    static func aspect(of picture: NSImage) -> CGFloat {
        picture.size.width / picture.size.height
    }
}

/// What a slot draws while its load has no picture.
enum PlaceholderTile {
    /// The missing art's tile, pulsing while the picture downloads.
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
        dimmed: Bool = false,
        name: Text? = nil
    ) {
        self.init(
            content: imageRef.map { .libraryImage($0) },
            contentMode: contentMode,
            pointSize: pointSize,
            fillsWidth: fillsWidth,
            cornerRadius: cornerRadius,
            ring: ring,
            shadow: shadow,
            dimmed: dimmed,
            name: name
        )
    }
}
