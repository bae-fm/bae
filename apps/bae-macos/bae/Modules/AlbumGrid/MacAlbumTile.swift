import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import MacComponents
import SwiftUI

/// One album tile of the grid, the design system's `MacAlbumTile`, drawn
/// as layers it lays out from its own width (`AlbumCardLayout`), from the
/// bottom: the selection's tint, the open album's ring backing, the cover's
/// shadow, the cover with its dim, the ring, and the title, artist line and
/// year. The lines draw once at the width the tile ends at (`finalWidth`),
/// inside a box that clips them to the tile's width now, so a tile that
/// narrows shows its final words from the start. The tile's layer clips
/// nothing: the shadow and the ring draw outside its frame.
final class MacAlbumTile: NSView {
    /// A mouse-down on the tile.
    struct Press {
        /// Where the mouse went down, in the window.
        let at: NSPoint
        /// Whether it went down on the retry face of a cover that failed to
        /// load.
        let onRetryFace: Bool
        /// Whether the pointer left the press, which made it a drag of the
        /// tile.
        var dragging = false
    }

    /// What the tile shows: the component's props.
    struct Props: Equatable {
        var title: String
        /// The artists line; none draws no line, and the year stands under
        /// the title.
        var artist: String?
        var year: Int32?
        var cover: BridgeImageRef?
        /// Whether the album's detail is open under this tile, which rings
        /// the cover.
        var open: Bool
        /// Whether the album is in the selection, which tints the tile.
        var selected: Bool
        /// Whether only another device holds the album's files, which dims
        /// the cover and words.
        var unplayable: Bool
        /// Whether the pointer stands over the tile, which shows the grid's
        /// options button (`optionsButton`) on the cover.
        var hover: Bool
    }

    /// What the grid does with a tile's input. Each reads the selection as
    /// it stands when it runs.
    struct Actions {
        /// A click with no drag, with the click's modifier keys.
        let tap: (NSEvent.ModifierFlags) -> Void
        let menu: () -> AlbumCardMenu
        /// What a drag of the tile carries.
        let payload: () -> String
    }

    override var isFlipped: Bool { true }

    let images: ImageStore
    let bugReporter: BugReports?
    var props: Props {
        didSet { propsChanged(from: oldValue) }
    }
    var actions: Actions
    var colors: AlbumCardColors? {
        didSet {
            if colors != oldValue { needsLayout = true }
        }
    }
    /// The direction the grid reads in: the lines start at its leading edge,
    /// and the options button stands at the cover's trailing corner.
    var layoutDirection = LayoutDirection.leftToRight {
        didSet {
            if layoutDirection != oldValue { needsLayout = true }
        }
    }
    /// The locale the grid writes in, whose digits the year takes.
    var locale: Locale {
        didSet {
            guard locale != oldValue else { return }
            makeElements()
            needsLayout = true
        }
    }
    /// The width the tile ends at, which its lines draw at.
    var finalWidth: CGFloat = 0 {
        didSet {
            if finalWidth != oldValue { needsLayout = true }
        }
    }
    /// Where the rows put the tile in the grid's document, which its
    /// accessibility frames give while the tile moves there.
    var modelFrame: CGRect = .zero
    /// The side the cover decodes at: the side of the grid's covers, which
    /// the grid gives at each pass outside a drag of the window's edge.
    /// Until the picture of a new side is decoded, the tile shows the one it
    /// has, scaled to the cover.
    var decodeSide: CGFloat {
        didSet {
            if decodeSide != oldValue { loadCover() }
        }
    }
    /// The grid's one options button, which the tile shows at its cover's
    /// top trailing corner while `props.hover`.
    weak var optionsButton: NSView? {
        didSet { showOptionsButton() }
    }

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

    /// The layers the tile lays out from its width, which move with it as
    /// its width changes: the lines inside `text` are as wide as the tile
    /// ends at, keep its leading edge, and `text` clips them.
    var motionLayers: [CALayer] {
        [
            tint, ringBacking, coverShadow, cover, dim, retryIcon, ring, text,
            title, artistLine, year,
        ]
    }

    /// What the cover shows.
    var face = AlbumCardFace.missing {
        didSet {
            guard face != oldValue else { return }
            if oldValue == .failed { removeAllToolTips() }
            needsLayout = true
        }
    }
    /// The cover's load, and what it loads.
    let load = CancellableTaskSlot()
    var loading: AlbumCardCoverRequest?
    /// How many times the person asked again for a cover that failed to
    /// load.
    var attempt = 0

    /// The mouse-down of a click or drag, until its mouse-up.
    var press: Press?
    /// The tile's children for VoiceOver, made again when its words
    /// change.
    var elements: AlbumCardElements?

    init(
        _ props: Props,
        actions: Actions,
        decodeSide: CGFloat,
        locale: Locale,
        images: ImageStore,
        bugReporter: BugReports?
    ) {
        self.props = props
        self.actions = actions
        self.decodeSide = decodeSide
        self.locale = locale
        self.images = images
        self.bugReporter = bugReporter
        super.init(frame: .zero)
        wantsLayer = true
        layerContentsRedrawPolicy = .never
        guard let layer else {
            preconditionFailure("an album tile's view has no layer")
        }
        cover.masksToBounds = true
        cover.cornerRadius = ThemeRadius.cover
        cover.contentsGravity = .resizeAspectFill
        cover.addSublayer(retryIcon)
        cover.addSublayer(dim)
        tint.cornerRadius = ThemeRadius.card
        tint.opacity = props.selected ? 1 : 0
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
        makeElements()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Draws what changed: the selection shows its tint at once, and hover
    /// shows or hides the options button; any other prop lays the tile out
    /// again.
    private func propsChanged(from old: Props) {
        if props.selected != old.selected {
            tint.opacity = props.selected ? 1 : 0
        }
        if props.hover != old.hover {
            showOptionsButton()
        }
        var drawn = props
        drawn.selected = old.selected
        drawn.hover = old.hover
        guard drawn != old else { return }
        if props.title != old.title || props.artist != old.artist
            || props.year != old.year || props.unplayable != old.unplayable
        {
            makeElements()
        }
        if props.cover != old.cover {
            loadCover()
        }
        needsLayout = true
    }

    /// The tile's layout at its width now.
    var cardLayout: AlbumCardLayout {
        AlbumCardLayout(
            width: bounds.width,
            showsArtistLine: props.artist != nil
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

extension MacAlbumTile {
    /// Shows the options button over the cover while the pointer stands
    /// over the tile, and gives it up otherwise.
    private func showOptionsButton() {
        guard let optionsButton else { return }
        if props.hover {
            if optionsButton.superview !== self {
                addSubview(optionsButton)
            }
            optionsButton.isHidden = false
            placeOptionsButton()
        }
        else if optionsButton.superview === self {
            optionsButton.removeFromSuperview()
        }
    }

    /// Puts the options button at the cover's top trailing corner, inset by
    /// the tile's padding.
    private func placeOptionsButton() {
        guard props.hover, let optionsButton, optionsButton.superview === self
        else { return }
        let layout = cardLayout
        let size = optionsButton.frame.size
        optionsButton.setFrameOrigin(
            layoutDirection.placed(
                CGRect(
                    origin: CGPoint(
                        x: layout.cover.maxX - ThemeSpace.compact - size.width,
                        y: layout.cover.minY + ThemeSpace.compact
                    ),
                    size: size
                ),
                inWidth: layout.width
            )
            .origin
        )
    }

    /// Lays the layers out at the tile's width now, and its lines at the
    /// width it ends at.
    private func layoutLayers() {
        placeOptionsButton()
        // A tile draws once it is in a window, at the window's scale.
        guard let colors, let scale = window?.backingScaleFactor else {
            return
        }
        let layout = cardLayout
        let open = props.open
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
            unplayable: props.unplayable
        )
        layoutLines(layout: layout, colors: colors, scale: scale)
    }

    private func layoutShadow(
        _ layout: AlbumCardLayout,
        colors: AlbumCardColors,
        scale: CGFloat,
        hidden: Bool
    ) {
        let picture = StretchableShadow.tile.picture(
            page: colors.page,
            color: colors.shadow,
            scale: scale
        )
        coverShadow.frame = StretchableShadow.tile.frame(around: layout.cover)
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
        layout: AlbumCardLayout,
        colors: AlbumCardColors,
        scale: CGFloat
    ) {
        // A tile the grid gave no width ends at its own.
        let final = AlbumCardLayout(
            width: finalWidth > 0 ? finalWidth : layout.width,
            showsArtistLine: props.artist != nil
        )
        let box = layout.text
        text.frame = box
        text.opacity =
            props.unplayable ? Float(ThemeOpacity.dimmed) : 1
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
            line.frame = layoutDirection.placed(
                CGRect(
                    x: 0,
                    y: frame.minY - final.text.minY,
                    width: frame.width,
                    height: frame.height
                ),
                inWidth: box.width
            )
            line.line = AlbumCardLine(
                words,
                role: role,
                color: color,
                width: frame.width,
                direction: layoutDirection
            )
        }
        place(
            title,
            props.title,
            at: final.title,
            role: .rowTitle,
            color: colors.title
        )
        place(
            artistLine,
            props.artist,
            at: final.artistLine,
            role: .detail,
            color: colors.artistLine
        )
        place(
            year,
            props.year.map { PressingText.year($0, locale: locale) },
            at: final.year,
            role: .detail,
            color: colors.year
        )
    }
}

extension MacAlbumTile: NSViewToolTipOwner {
    func view(
        _: NSView,
        stringForToolTip _: NSView.ToolTipTag,
        point _: NSPoint,
        userData _: UnsafeMutableRawPointer?
    ) -> String {
        ImagePlaceholderView.retryHelp
    }
}

#if DEBUG
    extension MacAlbumTile {
        // periphery:ignore
        /// A resting tile with no cover, which does nothing with its input.
        static func stub(
            title: String,
            artist: String? = nil,
            year: Int32? = nil,
            decodeSide: CGFloat
        ) -> MacAlbumTile {
            MacAlbumTile(
                Props(
                    title: title,
                    artist: artist,
                    year: year,
                    cover: nil,
                    open: false,
                    selected: false,
                    unplayable: false,
                    hover: false
                ),
                actions: Actions(
                    tap: { _ in },
                    menu: {
                        AlbumCardMenu(
                            targetCount: 1,
                            onPlay: {},
                            onAddToQueue: {},
                            onAddNext: {},
                            onDelete: {}
                        )
                    },
                    payload: { "" }
                ),
                decodeSide: decodeSide,
                locale: .autoupdatingCurrent,
                images: .stub(),
                bugReporter: nil
            )
        }
    }
#endif
