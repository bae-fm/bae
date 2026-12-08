import AppKit
import BaeKit

/// What an album card shows: the album's row as the grid's list holds it,
/// and whether the album's detail is open under this card.
struct AlbumCardContent: Equatable {
    let appearance: BridgeAlbumAppearance
    let isOpen: Bool

    var album: BridgeAlbum { appearance.album }
    var artistLine: String? { appearance.displayArtistLine?.text }
    var isUnplayable: Bool { appearance.primaryReleaseUnplayable }
}

/// What the grid does with a card's input. Each reads the selection as it
/// stands when it runs.
struct AlbumCardActions {
    /// A click with no drag, with the click's modifier keys.
    let tap: (NSEvent.ModifierFlags) -> Void
    let menu: () -> AlbumCardMenu
    /// What a drag of the card carries.
    let payload: () -> String
}

/// One album card of the grid, drawn as layers it lays out from its own
/// width (`AlbumCardLayout`), from the bottom: the selection's tint, the
/// open album's ring backing, the cover's shadow, the cover with its dim,
/// the ring, and the title, artist line and year. The lines draw once at the
/// width the card ends at (`finalWidth`), inside a box that clips them to the
/// card's width now, so a card that narrows shows its final words from the
/// start. The card's layer clips nothing: the shadow and the ring draw
/// outside its frame.
final class AlbumCardView: NSView {
    override var isFlipped: Bool { true }

    let images: ImageStore
    private(set) var content: AlbumCardContent?
    var actions: AlbumCardActions?
    var colors: AlbumCardColors? {
        didSet {
            if colors != oldValue { needsLayout = true }
        }
    }
    /// Whether the album is in the selection, which shows the tint at
    /// once.
    var isSelected = false {
        didSet {
            tint.opacity = isSelected ? 1 : 0
        }
    }
    /// The width the card ends at, which its lines draw at.
    var finalWidth: CGFloat = 0 {
        didSet {
            if finalWidth != oldValue { needsLayout = true }
        }
    }
    /// Where the rows put the card in the grid's document, which its
    /// accessibility frames give while the card moves there.
    var modelFrame: CGRect = .zero
    /// The side the cover decodes at: the side of the grid's covers when the
    /// card took its content. A later change of the width scales the decoded
    /// image and decodes nothing.
    private(set) var decodeSide: CGFloat = 0

    let tint: CALayer = StillLayer.make()
    let ringBacking: CALayer = StillLayer.make()
    let coverShadow: CALayer = StillLayer.make()
    let cover: CALayer = StillLayer.make()
    let dim: CALayer = StillLayer.make()
    let retryIcon: CALayer = StillLayer.make()
    let ring: CALayer = StillLayer.make()
    let text: CALayer = StillLayer.make()
    let title: AlbumCardLineLayer = StillLayer.make()
    let artistLine: AlbumCardLineLayer = StillLayer.make()
    let year: AlbumCardLineLayer = StillLayer.make()

    /// What the cover shows.
    var face = AlbumCardFace.missing {
        didSet {
            guard face != oldValue else { return }
            if oldValue == .failed { removeAllToolTips() }
            needsLayout = true
        }
    }
    /// The cover's load, while it runs, and what it loads.
    var load: Task<Void, Never>?
    var loading: AlbumCardCoverRequest?
    /// How many times the person asked again for a cover that failed to
    /// load.
    var attempt = 0

    /// The point of the mouse-down of a click or drag, until its mouse-up.
    var pressedAt: NSPoint?
    var dragging = false
    /// The card's children for VoiceOver, made again when its content
    /// changes.
    var elements: AlbumCardElements?

    init(images: ImageStore) {
        self.images = images
        super.init(frame: .zero)
        wantsLayer = true
        layerContentsRedrawPolicy = .never
        guard let layer else {
            preconditionFailure("an album card's view has no layer")
        }
        cover.masksToBounds = true
        cover.cornerRadius = ThemeRadius.cover
        cover.contentsGravity = .resizeAspectFill
        cover.addSublayer(retryIcon)
        cover.addSublayer(dim)
        tint.cornerRadius = ThemeRadius.card
        ringBacking.cornerRadius = ThemeRadius.cover + Artwork.ringGap
        ring.cornerRadius =
            ThemeRadius.cover + Artwork.ringGap + Artwork.ringWidth
        ring.borderWidth = Artwork.ringWidth
        text.masksToBounds = true
        for line in [title, artistLine, year] {
            text.addSublayer(line)
        }
        for part in [tint, ringBacking, coverShadow, cover, ring, text] {
            layer.addSublayer(part)
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes what the card shows, with the side its cover decodes at.
    func show(_ content: AlbumCardContent, decodeSide: CGFloat) {
        guard content != self.content || decodeSide != self.decodeSide else {
            return
        }
        self.content = content
        self.decodeSide = decodeSide
        makeElements()
        loadCover()
        needsLayout = true
    }

    /// The card's layout at its width now.
    var cardLayout: AlbumCardLayout {
        AlbumCardLayout(
            width: bounds.width,
            showsArtistLine: content?.artistLine != nil
        )
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        layoutLayers()
    }

    override func layout() {
        super.layout()
        layoutLayers()
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        loadCover()
        needsLayout = true
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if window == nil {
            stopLoading()
        }
        else {
            loadCover()
            needsLayout = true
        }
    }
}

extension AlbumCardView {
    /// Lays the layers out at the card's width now, and its lines at the
    /// width it ends at.
    private func layoutLayers() {
        // A card draws once it is in a window, at the window's scale.
        guard let content, let colors, let scale = window?.backingScaleFactor
        else { return }
        let layout = cardLayout
        let open = content.isOpen
        tint.frame = CGRect(
            x: 0,
            y: 0,
            width: layout.width,
            height: layout.height
        )
        tint.backgroundColor = colors.accentSoft
        ringBacking.frame = layout.ringBacking
        ringBacking.backgroundColor = colors.page
        ringBacking.opacity = open ? 1 : 0
        ring.frame = layout.ring
        ring.borderColor = colors.accent
        ring.opacity = open ? 1 : 0
        layoutShadow(layout, colors: colors, scale: scale, hidden: open)
        layoutCover(
            layout,
            colors: colors,
            scale: scale,
            unplayable: content.isUnplayable
        )
        layoutLines(content, layout: layout, colors: colors, scale: scale)
    }

    private func layoutShadow(
        _ layout: AlbumCardLayout,
        colors: AlbumCardColors,
        scale: CGFloat,
        hidden: Bool
    ) {
        let picture = AlbumCardShadow.picture(
            page: colors.page,
            shadow: colors.shadow,
            scale: scale
        )
        let room = AlbumCardShadow.room
        coverShadow.frame = layout.cover.insetBy(dx: -room, dy: -room)
        coverShadow.contents = picture.image
        coverShadow.contentsScale = scale
        coverShadow.contentsCenter = picture.center
        coverShadow.opacity = hidden ? 0 : 1
    }

    private func layoutCover(
        _ layout: AlbumCardLayout,
        colors: AlbumCardColors,
        scale: CGFloat,
        unplayable: Bool
    ) {
        cover.frame = layout.cover
        dim.frame = cover.bounds
        dim.backgroundColor = colors.page
        dim.opacity = unplayable ? Float(1 - ThemeOpacity.dimmed) : 0
        switch face {
        case .missing:
            cover.contents = nil
            cover.backgroundColor = colors.missingArt
            retryIcon.opacity = 0
        case .image(let image):
            cover.contents = image
            cover.backgroundColor = nil
            retryIcon.opacity = 0
        case .failed:
            cover.contents = nil
            cover.backgroundColor = colors.accentSoft
            let icon = AlbumCardFace.retryIcon(
                coverSide: decodeSide,
                color: colors.accent
            )
            retryIcon.contents = icon
            retryIcon.contentsScale = scale
            retryIcon.frame = CGRect(
                x: (cover.bounds.width - icon.size.width) / 2,
                y: (cover.bounds.height - icon.size.height) / 2,
                width: icon.size.width,
                height: icon.size.height
            )
            retryIcon.opacity = 1
            // The retry's help shows over the cover.
            removeAllToolTips()
            addToolTip(layout.cover, owner: self, userData: nil)
        }
    }

    /// Lays the lines out at the width the card ends at, in a box as wide
    /// as the card's lines are now.
    private func layoutLines(
        _ content: AlbumCardContent,
        layout: AlbumCardLayout,
        colors: AlbumCardColors,
        scale: CGFloat
    ) {
        let final = AlbumCardLayout(
            width: max(finalWidth, layout.width),
            showsArtistLine: content.artistLine != nil
        )
        let box = layout.text
        text.frame = box
        text.opacity =
            content.isUnplayable ? Float(ThemeOpacity.dimmed) : 1
        func place(
            _ line: AlbumCardLineLayer,
            _ words: String?,
            at frame: CGRect?,
            role: ThemeText,
            color: CGColor
        ) {
            guard let words, let frame else {
                line.line = nil
                line.isHidden = true
                return
            }
            line.isHidden = false
            line.contentsScale = scale
            // Each line stands as far below the lines' top at every width.
            line.frame = CGRect(
                x: 0,
                y: frame.minY - final.text.minY,
                width: frame.width,
                height: frame.height
            )
            line.line = AlbumCardLine(
                words,
                role: role,
                color: color,
                width: frame.width
            )
        }
        place(
            title,
            content.album.title,
            at: final.title,
            role: .rowTitle,
            color: colors.title
        )
        place(
            artistLine,
            content.artistLine,
            at: final.artistLine,
            role: .detail,
            color: colors.artistLine
        )
        place(
            year,
            content.album.year.map(String.init),
            at: final.year,
            role: .detail,
            color: colors.year
        )
    }
}

extension AlbumCardView: NSViewToolTipOwner {
    func view(
        _: NSView,
        stringForToolTip _: NSView.ToolTipTag,
        point _: NSPoint,
        userData _: UnsafeMutableRawPointer?
    ) -> String {
        ImagePlaceholderView.retryHelp
    }
}
