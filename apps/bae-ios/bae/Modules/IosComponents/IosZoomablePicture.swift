import BaeKit
import BaeKitServices
import SwiftUI
import UIKit

/// A gallery picture, which the person pinches to zoom and drags to pan
/// while zoomed. It shows the copy decoded to fit the screen, and once
/// zoomed past it draws the picture from the tiles core cuts, asking for
/// those on screen at the level the zoom needs. The zoom stays until the
/// person zooms out or the picture leaves (`shown` false). At the fitted
/// size, a drag down moves the picture and, past a distance, runs
/// `onDismiss`, and a sideways drag is left to the pager. A double-tap
/// zooms to the picture's own pixels about the point tapped, or back to the
/// fitted size while zoomed, and a tap off the picture runs `onDismiss`. A
/// picture with no tiles zooms by neither gesture.
public struct IosZoomablePicture: UIViewRepresentable {
    /// The picture as core names it for its tiles; nil for one that no
    /// viewer zooms.
    let picture: BridgeCoverImageSource?
    /// The copy decoded to fit the screen.
    let fit: DecodedImage
    /// What VoiceOver names the picture: what it shows, as the caption names it.
    let label: String
    /// Whether the picture is the gallery's shown page.
    let shown: Bool
    let images: ImageStore
    let bugReporter: BugReports
    /// Core could not give the picture's tiles, which the gallery shows.
    let onFailure: (_ failure: LightboxFailure) -> Void
    let onDismiss: () -> Void

    public init(
        picture: BridgeCoverImageSource?,
        fit: DecodedImage,
        label: String,
        shown: Bool,
        images: ImageStore,
        bugReporter: BugReports,
        onFailure: @escaping (_ failure: LightboxFailure) -> Void,
        onDismiss: @escaping () -> Void
    ) {
        self.picture = picture
        self.fit = fit
        self.label = label
        self.shown = shown
        self.images = images
        self.bugReporter = bugReporter
        self.onFailure = onFailure
        self.onDismiss = onDismiss
    }

    public func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    public func makeUIView(context: Context) -> IosZoomScrollView {
        let view = IosZoomScrollView(fit: fit, zooms: picture != nil)
        context.coordinator.attach(
            to: view,
            picture: picture,
            images: images,
            bugReporter: bugReporter
        )
        update(view, coordinator: context.coordinator)
        return view
    }

    public func updateUIView(_ view: IosZoomScrollView, context: Context) {
        update(view, coordinator: context.coordinator)
    }

    public static func dismantleUIView(_: IosZoomScrollView, coordinator: Coordinator) {
        coordinator.close()
    }

    private func update(_ view: IosZoomScrollView, coordinator: Coordinator) {
        coordinator.onFailure = onFailure
        view.onDismiss = onDismiss
        view.requestLevels = { [weak coordinator] in coordinator?.readLevels() }
        view.picture.accessibilityLabel = label
        if !shown {
            view.zoomOut()
        }
    }

    @MainActor
    public final class Coordinator: NSObject, UIScrollViewDelegate {
        var onFailure: (_ failure: LightboxFailure) -> Void = { _ in }
        private weak var view: IosZoomScrollView?
        private var source: PictureTileSource?

        func attach(
            to view: IosZoomScrollView,
            picture: BridgeCoverImageSource?,
            images: ImageStore,
            bugReporter: BugReports
        ) {
            self.view = view
            view.delegate = self
            guard let picture else { return }
            let source = PictureTileSource(
                picture: picture,
                images: images,
                bugReporter: bugReporter,
                levelsArrived: { [weak self] tiles in
                    self?.view?.levelsArrived(tiles)
                    self?.moved()
                },
                tileArrived: { [weak self] key in
                    self?.view?.picture.tiles.tileArrived(key)
                },
                failed: { [weak self] failure in
                    self?.onFailure(failure)
                }
            )
            self.source = source
            view.picture.tiles.source = source
        }

        func close() {
            source?.close()
        }

        func readLevels() {
            source?.readLevels()
        }

        public func viewForZooming(in scrollView: UIScrollView) -> UIView? {
            view?.picture
        }

        public func scrollViewWillBeginZooming(_: UIScrollView, with _: UIView?) {
            source?.readLevels()
        }

        public func scrollViewDidZoom(_: UIScrollView) {
            view?.centrePicture()
            moved()
        }

        public func scrollViewDidScroll(_: UIScrollView) {
            moved()
        }

        /// The zoom or the pan changed: keep only the tiles now on screen.
        private func moved() {
            guard let view else { return }
            if view.isZoomed {
                source?.readLevels()
            }
            if let wanted = view.tilesOnScreen() {
                source?.keepOnly(wanted)
            }
        }
    }
}

/// The scroll view that zooms the picture: it fits the picture to the
/// screen at rest and keeps it centred while it is smaller than the screen.
public final class IosZoomScrollView: UIScrollView, UIGestureRecognizerDelegate {
    let picture: IosZoomedPictureView
    var onDismiss: () -> Void = {}
    /// Ask core for the picture's levels, which say how far its own pixels
    /// reach.
    var requestLevels: () -> Void = {}
    private let aspect: CGSize
    /// Whether a pinch and a double-tap zoom the picture.
    private let zooms: Bool
    private lazy var dismissDrag = UIPanGestureRecognizer(
        target: self,
        action: #selector(dragged(_:))
    )
    private lazy var doubleTap: UITapGestureRecognizer = {
        let tap = UITapGestureRecognizer(target: self, action: #selector(doubleTapped(_:)))
        tap.numberOfTapsRequired = 2
        return tap
    }()
    private lazy var tapOff = UITapGestureRecognizer(
        target: self,
        action: #selector(tappedOff)
    )
    /// Where a double-tap zoomed in before the levels arrived, in the
    /// picture's points; the zoom then moves to the picture's own pixels.
    private var zoomedAt: CGPoint?

    /// How far a drag down moves the picture before letting go closes the
    /// gallery, as the Android gallery's.
    private static let dismissDistance: CGFloat = 150

    init(fit: DecodedImage, zooms: Bool) {
        picture = IosZoomedPictureView(fit: fit)
        self.zooms = zooms
        aspect = fit.image.size
        super.init(frame: .zero)
        showsVerticalScrollIndicator = false
        showsHorizontalScrollIndicator = false
        contentInsetAdjustmentBehavior = .never
        bouncesZoom = true
        minimumZoomScale = 1
        maximumZoomScale = zoomLimit
        decelerationRate = .fast
        addSubview(picture)
        dismissDrag.delegate = self
        addGestureRecognizer(dismissDrag)
        if zooms {
            doubleTap.delegate = self
            addGestureRecognizer(doubleTap)
        }
        tapOff.delegate = self
        addGestureRecognizer(tapOff)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /// Whether the picture is zoomed past the screen.
    var isZoomed: Bool { zoomScale > 1.01 }

    /// How far the person can zoom: not at all for a picture that doesn't
    /// zoom, so that UIKit takes no pinch on it.
    private var zoomLimit: CGFloat { zooms ? picture.maxZoom : minimumZoomScale }

    /// Back to the fitted size.
    func zoomOut() {
        guard zoomScale != minimumZoomScale else { return }
        setZoomScale(minimumZoomScale, animated: false)
    }

    public override func didMoveToWindow() {
        super.didMoveToWindow()
        picture.backingScale = window?.screen.scale
        maximumZoomScale = zoomLimit
    }

    public override func layoutSubviews() {
        super.layoutSubviews()
        let stage = bounds.size
        guard aspect.width > 0, aspect.height > 0, stage.width > 0,
            stage.height > 0, !isZoomed
        else {
            centrePicture()
            return
        }
        let scale = min(stage.width / aspect.width, stage.height / aspect.height)
        let size = CGSize(
            width: (aspect.width * scale).rounded(),
            height: (aspect.height * scale).rounded()
        )
        if picture.bounds.size != size {
            zoomScale = 1
            picture.sized(to: size)
            contentSize = size
            maximumZoomScale = zoomLimit
        }
        centrePicture()
    }

    /// Keep the picture centred on each side it is smaller than the screen.
    func centrePicture() {
        let size = picture.frame.size
        picture.center = CGPoint(
            x: max(size.width, bounds.width) / 2,
            y: max(size.height, bounds.height) / 2
        )
    }

    func levelsArrived(_ tiles: BridgePictureTiles) {
        picture.levelsArrived(tiles)
        maximumZoomScale = zoomLimit
        if let point = zoomedAt {
            zoomedAt = nil
            if isZoomed { zoom(about: point) }
        }
    }

    // MARK: The double-tap and the tap off the picture

    /// The zoom a double-tap goes to: one picture pixel for each screen
    /// pixel, or twice the fitted size when that is more, and twice the
    /// fitted size until the levels say how far the pixels reach.
    private var doubleTapZoom: CGFloat {
        guard let grid = picture.grid, let backing = picture.backingScale,
            picture.bounds.width > 0
        else { return PictureTileGrid.leastDoubleTapZoom }
        return grid.doubleTapZoom(backingScale: backing)
    }

    /// Zoom to `doubleTapZoom`, keeping `point` (in the picture's points)
    /// under the finger.
    private func zoom(about point: CGPoint) {
        let scale = doubleTapZoom
        let size = CGSize(width: bounds.width / scale, height: bounds.height / scale)
        zoom(
            to: CGRect(
                x: point.x - size.width / 2,
                y: point.y - size.height / 2,
                width: size.width,
                height: size.height
            ),
            animated: true
        )
    }

    @objc
    private func doubleTapped(_ tap: UITapGestureRecognizer) {
        guard tap.state == .ended else { return }
        guard !isZoomed else {
            setZoomScale(minimumZoomScale, animated: true)
            return
        }
        let point = tap.location(in: picture)
        if picture.grid == nil {
            zoomedAt = point
            requestLevels()
        }
        zoom(about: point)
    }

    @objc
    private func tappedOff() {
        onDismiss()
    }

    public func gestureRecognizer(
        _ recognizer: UIGestureRecognizer,
        shouldReceive touch: UITouch
    ) -> Bool {
        let onPicture = picture.bounds.contains(touch.location(in: picture))
        if recognizer === tapOff { return !onPicture }
        if recognizer === doubleTap { return onPicture }
        return true
    }

    /// The tiles on screen at the level the zoom draws, and those a tile
    /// beyond each side; nil before the levels arrive or at rest.
    func tilesOnScreen() -> Set<PictureTileKey>? {
        guard isZoomed, let grid = picture.grid,
            let backing = picture.backingScale
        else { return nil }
        let edge =
            picture.bounds.width / CGFloat(grid.tiles.levels[0].width)
            * CGFloat(grid.tiles.tileEdge)
        let visible = convert(bounds, to: picture)
            .insetBy(dx: -edge, dy: -edge)
        // The pixels per point the tiled layer draws at this zoom: the power
        // of two at or above it, as the layer steps between its levels of
        // detail.
        let drawn = backing * pow(2, ceil(log2(max(zoomScale, 1))))
        return Set(grid.keys(level: grid.level(forScale: drawn), in: visible))
    }

    // MARK: The drag down that closes the gallery

    public override func gestureRecognizerShouldBegin(
        _ recognizer: UIGestureRecognizer
    ) -> Bool {
        guard recognizer === dismissDrag else {
            return super.gestureRecognizerShouldBegin(recognizer)
        }
        let velocity = dismissDrag.velocity(in: self)
        return !isZoomed && velocity.y > abs(velocity.x)
    }

    /// The drag down runs beside the scroll view's own pan, which at the
    /// fitted size moves nothing.
    public func gestureRecognizer(
        _ recognizer: UIGestureRecognizer,
        shouldRecognizeSimultaneouslyWith _: UIGestureRecognizer
    ) -> Bool {
        recognizer === dismissDrag
    }

    @objc
    private func dragged(_ drag: UIPanGestureRecognizer) {
        let down = max(0, drag.translation(in: self).y)
        switch drag.state {
        case .changed:
            // The zoom sets the picture's own transform, so the drag moves
            // the scroll view.
            transform = CGAffineTransform(translationX: 0, y: down)
        case .ended where down > Self.dismissDistance:
            onDismiss()
        case .ended, .cancelled, .failed:
            UIView.animate(withDuration: 0.2) {
                self.transform = .identity
            }
        default:
            break
        }
    }
}

/// The picture the scroll view zooms: the fitted copy, and the tiles over
/// it.
final class IosZoomedPictureView: UIView {
    /// How far a zoom goes before the levels arrive and say how far the
    /// picture's own pixels reach.
    static let zoomBeforeLevels: CGFloat = 8

    let tiles = IosTiledPictureView()
    private let copy = UIImageView()
    /// The fitted copy's width in pixels.
    private let copyPixels: Int
    private(set) var grid: PictureTileGrid?
    private(set) var maxZoom = zoomBeforeLevels
    /// The pixels the screen draws for a point; nil until the view is in a
    /// window.
    var backingScale: CGFloat? {
        didSet { updateZoomLimit() }
    }

    init(fit: DecodedImage) {
        copyPixels = fit.bitmap.width
        super.init(frame: .zero)
        copy.image = fit.image
        copy.contentMode = .scaleToFill
        copy.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        tiles.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(copy)
        addSubview(tiles)
        isAccessibilityElement = true
        accessibilityTraits = .image
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /// The view took its size for the screen.
    func sized(to size: CGSize) {
        bounds = CGRect(origin: .zero, size: size)
        copy.frame = bounds
        tiles.frame = bounds
        if let levels = grid?.tiles {
            levelsArrived(levels)
        }
    }

    func levelsArrived(_ levels: BridgePictureTiles) {
        let grid = PictureTileGrid(
            tiles: levels,
            size: bounds.size,
            copyPixels: copyPixels
        )
        self.grid = grid
        tiles.grid = grid
        updateZoomLimit()
    }

    /// Zoom until a pixel of the picture covers two of the screen's, once
    /// both the picture's levels and the screen are known.
    private func updateZoomLimit() {
        guard let grid, let backingScale, bounds.width > 0 else { return }
        maxZoom = grid.maxZoom(backingScale: backingScale)
        tiles.drawLevelsOfDetail(above: Int(ceil(log2(maxZoom))))
    }
}

/// The picture's tiles, which a tiled layer draws on its own threads as they
/// come on screen at the level of detail the zoom needs.
final class IosTiledPictureView: UIView {
    private let drawer = IosTileDrawer()

    override static var layerClass: AnyClass { CATiledLayer.self }

    private var tiled: CATiledLayer {
        guard let tiled = layer as? CATiledLayer else {
            preconditionFailure("the layer class is CATiledLayer")
        }
        return tiled
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = false
        isUserInteractionEnabled = false
        tiled.tileSize = CGSize(width: 512, height: 512)
        drawLevelsOfDetail(
            above: Int(ceil(log2(IosZoomedPictureView.zoomBeforeLevels)))
        )
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    var source: PictureTileSource? {
        get { drawer.state.source }
        set { drawer.update { $0.source = newValue } }
    }

    var grid: PictureTileGrid? {
        get { drawer.state.grid }
        set {
            drawer.update { $0.grid = newValue }
            setNeedsDisplay()
        }
    }

    /// Draw `levels` levels of detail above the screen's, and the screen's.
    func drawLevelsOfDetail(above levels: Int) {
        tiled.levelsOfDetail = levels + 1
        tiled.levelsOfDetailBias = levels
    }

    func tileArrived(_ key: PictureTileKey) {
        guard let grid else { return }
        setNeedsDisplay(grid.rect(of: key))
    }

    /// Runs on the tiled layer's threads, in a context whose space runs down
    /// from the top left in the view's points, so it reads only the drawer.
    nonisolated override func draw(_ rect: CGRect) {
        guard let context = UIGraphicsGetCurrentContext() else { return }
        let state = drawer.state
        guard let source = state.source, let grid = state.grid else { return }
        source.draw(
            grid,
            in: context,
            rect: rect,
            scale: abs(context.ctm.a),
            requesting: true
        )
    }
}

/// What the tiled layer's threads read to draw, behind a lock.
private final class IosTileDrawer: @unchecked Sendable {
    struct State {
        var source: PictureTileSource?
        var grid: PictureTileGrid?
    }

    private let lock = NSLock()
    private var current = State()

    var state: State { lock.withLock { current } }

    func update(_ change: (inout State) -> Void) {
        lock.withLock { change(&current) }
    }
}
