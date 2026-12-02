import AppKit
import ApplicationServices
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the side pane opens and closes over the real main
/// window, watched from outside the grid: each display frame reads the
/// grid's scroll view from AppKit and every album card's frame from the
/// accessibility tree, as the person sees them, so that the test reads no
/// state of the grid's own.
///
/// At each scroll place, with and without an open album, and in the grid
/// grouped by artist, both once the person has scrolled the grouped grid and
/// right after the person groups a grid they scrolled, for both the opening
/// and the closing:
/// - the scroll stays inside the content;
/// - the album on top before the pane opens keeps its height on screen on
///   every frame of both moves, unless the scroll comes to rest at the
///   content's start or end, where the scroll cannot keep it there;
/// - every card moves and resizes from its place before the toggle to its
///   place after it in a straight line, as far along as the side pane has
///   come on every frame, with no jump;
/// - the pane closing brings the grid back to where it stood before the pane
///   opened.
///
/// The test reads the motion itself, so it keeps animation on. Its checks
/// hold for any pacing of the frames: each judges a frame by the side
/// pane's place in it and by the rest before and after the toggle.
@MainActor
@Suite("Library side pane motion", .serialized)
struct LibrarySidePaneMotionTests {
    /// A toggle whose frames have not come to rest by then fails.
    nonisolated static let runAtMost: Duration = .seconds(8)
    /// The grid ends its move once the side pane's spring is removed, which
    /// comes after the cards have stopped on screen: the frames come to rest
    /// once they have read the same for longer than that takes.
    nonisolated static let restFor: CFTimeInterval = 1
    nonisolated static let lastAlbum = HostedMainWindow.albumCount - 1

    /// When the grid groups its albums by artist.
    enum Grouping: Sendable, CustomStringConvertible {
        case none
        /// Before the person scrolls to the place.
        case beforeScroll
        /// Once the person has scrolled to the place: the new list leaves
        /// the grid with no slot the person scrolled to.
        case afterScroll

        var description: String {
            switch self {
            case .none: ""
            case .beforeScroll: "-grouped"
            case .afterScroll: "-regrouped"
            }
        }
    }

    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let open: Int?
        var grouping = Grouping.none

        var name: String {
            "\(place)-\(open == nil ? "none" : "open")\(grouping)"
        }
        var testDescription: String { name }
    }

    nonisolated static let sweep: [Scene] =
        [HostedMainWindow.Place.top, .share(0.4), .beforeEnd(150), .end]
        .flatMap { place in
            [
                Scene(place: place, open: nil),
                Scene(place: place, open: lastAlbum),
            ]
        }
        + [HostedMainWindow.Place.share(0.4), .beforeEnd(150)]
        .flatMap { place in
            [Grouping.beforeScroll, .afterScroll]
                .map { Scene(place: place, open: nil, grouping: $0) }
        }

    @Test("the cards move with the side pane", arguments: sweep)
    func toggle(scene: Scene) async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: scene.open,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        if scene.grouping == .beforeScroll {
            try await hosted.groupByArtist()
        }
        try await hosted.place(scene.place)
        if scene.grouping == .afterScroll {
            try await hosted.groupByArtist()
        }
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)
        let before = try #require(
            watch.frames.last,
            "\(scene.name): no frame before the pane opens"
        )
        // Over the open album's detail, the album on top can be out of view;
        // the detail's place is then what keeps the cards still.
        let held = before.top

        for opening in [true, false] {
            let direction = "\(scene.name) \(opening ? "open" : "close")"
            let start = try #require(
                watch.frames.last,
                "\(direction): no frame before the toggle"
            )
            watch.record()
            hosted.uiStore.toggleSidePane()
            try await watch.untilRest(afterMotion: true)
            let frames = [start] + watch.frames
            let end = try #require(frames.last)
            let found =
                MotionCheck.scroll(frames)
                + (held.map { MotionCheck.held($0, frames) } ?? [])
                + MotionCheck.followsPane(frames, start: start, end: end)
                + (opening ? [] : MotionCheck.returned(end, to: before))
            #expect(
                found.isEmpty,
                "\(direction): \(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}

/// What one display frame shows of the grid.
struct MotionFrame: Sendable {
    /// An album card's title and frame, in points from the grid's visible
    /// top-left.
    struct Card: Equatable, Sendable {
        let words: String
        let frame: CGRect
    }

    let number: Int
    /// When the display showed this frame, and how long a frame lasts.
    let time: CFTimeInterval
    let frameDuration: CFTimeInterval
    /// How long the watch took to read the frame before this one, so that a
    /// missed display frame tells the watch's time from the app's.
    var readTime: CFTimeInterval = 0
    let offset: CGFloat
    let end: CGFloat
    /// The grid's content height; the scroll's end also follows the visible
    /// height, which the header above the grid changes as it folds.
    let contentHeight: CGFloat
    let visibleHeight: CGFloat
    let visibleWidth: CGFloat
    /// The album cards in view, top to bottom, left to right.
    let cards: [Card]
    /// The top of the open album's first track row in view, in points from
    /// the grid's visible top; nil when no track row of the detail is in
    /// view.
    var detailTop: CGFloat?
    /// The frame of the first element the open album's detail names, in
    /// points from the grid's visible top-left, while the tree holds the
    /// detail: its top is the detail's top.
    var detail: CGRect?
    /// The title the detail shows, while the tree holds the detail.
    var detailTitle: String?
    /// The height of the grid's full-width slot, the open album's detail,
    /// as the grid frames it, in view or not; nil when the grid has none.
    var slotHeight: CGFloat?
    /// The top of that slot in points from the grid's visible top.
    var slotTop: CGFloat?
    /// How many elements the reading could not read: elements of views that
    /// went away while the watch read the tree, and cards the layout had not
    /// placed yet, so that the reading may miss what the frame showed.
    var failedReads = 0
    /// Every album card the tree holds, in view or not, which tells a frame
    /// whose cards stand out of view from one that built none.
    var built: [Card] = []

    /// The album on top: the first of the first row less than half of
    /// which is scrolled past the top.
    var top: Card? { cards.first { $0.frame.midY >= 0 } }

    func card(_ words: String) -> Card? {
        cards.first { $0.words == words }
    }

    /// What this frame shows otherwise than `other`.
    func change(from other: MotionFrame) -> String {
        var parts: [String] = []
        if offset != other.offset || end != other.end {
            parts.append(
                "offset \(MotionCheck.points(other.offset)) of \(MotionCheck.points(other.end)) to \(MotionCheck.points(offset)) of \(MotionCheck.points(end))"
            )
        }
        if visibleHeight != other.visibleHeight
            || visibleWidth != other.visibleWidth
        {
            parts.append("visible size")
        }
        if detailTitle != other.detailTitle {
            parts.append(
                "detail title \(other.detailTitle ?? "none") to \(detailTitle ?? "none")"
            )
        }
        if detail != other.detail {
            parts.append(
                "detail \(other.detail.map(MotionCheck.rect) ?? "none") to \(detail.map(MotionCheck.rect) ?? "none")"
            )
        }
        if detailTop != other.detailTop {
            parts.append(
                "detail top \(other.detailTop.map(MotionCheck.points) ?? "none") to \(detailTop.map(MotionCheck.points) ?? "none")"
            )
        }
        if cards != other.cards {
            let moved = cards.filter { !other.cards.contains($0) }.prefix(2)
                .map { "\($0.words) at \(MotionCheck.rect($0.frame))" }
            parts.append(
                "cards \(other.cards.count) to \(cards.count): \(moved.joined(separator: ", "))"
            )
        }
        return "#\(number): \(parts.joined(separator: "; "))"
    }

    func showsSame(as other: MotionFrame) -> Bool {
        offset == other.offset && end == other.end
            && visibleHeight == other.visibleHeight
            && visibleWidth == other.visibleWidth && cards == other.cards
            && detailTop == other.detailTop && detail == other.detail
            && detailTitle == other.detailTitle
    }
}

/// The rules each toggle's frames keep, each returning what breaks it.
enum MotionCheck {
    /// The scroll stays inside the content on every frame.
    static func scroll(_ frames: [MotionFrame]) -> [String] {
        frames.compactMap { frame in
            frame.offset < -0.5 || frame.offset > frame.end + 0.5
                ? "#\(frame.number): offset \(points(frame.offset)) outside 0...\(points(frame.end))"
                : nil
        }
    }

    /// The album on top keeps its height on screen, unless the scroll comes
    /// to rest at the content's start or end.
    static func held(_ held: MotionFrame.Card, _ frames: [MotionFrame])
        -> [String]
    {
        guard let rest = frames.last,
            rest.offset > 0.5, rest.offset < rest.end - 0.5
        else { return [] }
        return frames.compactMap { frame in
            guard let card = frame.card(held.words) else {
                let top = frame.top.map {
                    "\($0.words) at \(points($0.frame.minY))"
                }
                return
                    "#\(frame.number): \(held.words) out of view at offset \(points(frame.offset)) of \(points(frame.end)), \(frame.cards.count) cards, top \(top ?? "none")"
            }
            if abs(card.frame.minY - held.frame.minY) <= 1 {
                return nil
            }
            return
                "#\(frame.number): \(held.words) at \(points(card.frame.minY)), not \(points(held.frame.minY))"
        }
    }

    /// The grid shows what it showed before the pane opened: every card at
    /// the same place, or, with no card in view, the same offset. Rows above
    /// the view that load while the pane moves can take another height,
    /// such as grouped cards that show no artist line, so with cards in view
    /// the offset can differ while nothing on screen does.
    static func returned(_ rest: MotionFrame, to before: MotionFrame)
        -> [String]
    {
        var found: [String] = []
        if before.cards.isEmpty, abs(rest.offset - before.offset) > 0.5 {
            found.append(
                "offset \(points(rest.offset)) after the close, not \(points(before.offset))"
            )
        }
        for card in before.cards {
            guard let back = rest.card(card.words) else {
                found.append("\(card.words) out of view after the close")
                continue
            }
            if distance(back.frame, card.frame) > 1 {
                found.append(
                    "\(card.words) at \(rect(back.frame)) after the close, not \(rect(card.frame))"
                )
            }
        }
        return found
    }

    /// Every card in view before and after the toggle stands, on every
    /// frame, on the straight path from its first frame to its last, as far
    /// along it as the side pane has come: as far as the grid's visible
    /// width has come from its width before the toggle to its width after.
    /// SwiftUI moves a frame's edges in a straight line at the animation's
    /// pace, so a card that moves on the pane's spring from the pane's first
    /// frame stays on that place. A card that jumps, lags the pane, or takes
    /// another path stands off it.
    static func followsPane(
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        let widthChange = end.visibleWidth - start.visibleWidth
        guard abs(widthChange) > 1 else {
            return ["the grid's width did not change with the side pane"]
        }
        var found: [String] = []
        var judged = 0
        var traced = false
        for card in start.cards {
            guard let last = end.card(card.words),
                distance(card.frame, last.frame) > 2
            else { continue }
            var path: [String] = []
            var missedAny = false
            for frame in frames {
                guard let seen = frame.card(card.words) else { continue }
                let share =
                    (frame.visibleWidth - start.visibleWidth) / widthChange
                if share > 0.05, share < 0.95 {
                    judged += 1
                }
                let expected = between(card.frame, last.frame, share)
                let missed = min(
                    distance(seen.frame, expected),
                    contentsDistance(seen.frame, expected)
                )
                path.append(
                    "#\(frame.number) \(Int(share * 100))% offset \(points(frame.offset)) at \(rect(seen.frame)) not \(rect(expected))"
                )
                if missed > 3 {
                    missedAny = true
                    found.append(
                        "#\(frame.number): \(card.words) stands \(points(missed)) off its place with the pane at \(Int(share * 100))%"
                    )
                }
            }
            if missedAny, !traced {
                traced = true
                found.insert(
                    "\(card.words)'s path: \(path.joined(separator: "; "))",
                    at: 0
                )
            }
        }
        // Readings while the pane moves are what tell a card that moves
        // with it from one that jumps.
        let moved = start.cards.contains { card in
            end.card(card.words).map { distance(card.frame, $0.frame) > 2 }
                ?? false
        }
        if moved, judged < 3 {
            let widths = frames.map {
                "#\($0.number) \(points($0.visibleWidth)) at \(points($0.time * 1000))ms after reading \(points($0.readTime * 1000))ms, \($0.built.count) built"
            }
            found.append(
                "only \(judged) readings of a moving card fell while the pane moved; the grid's width by frame: \(widths.joined(separator: " "))"
            )
        }
        return found
    }

    static func rect(_ r: CGRect) -> String {
        "(\(points(r.minX)), \(points(r.minY)), \(points(r.width))x\(points(r.height)))"
    }

    static func between(_ a: CGRect, _ b: CGRect, _ share: CGFloat) -> CGRect {
        CGRect(
            x: a.minX + (b.minX - a.minX) * share,
            y: a.minY + (b.minY - a.minY) * share,
            width: a.width + (b.width - a.width) * share,
            height: a.height + (b.height - a.height) * share
        )
    }

    /// How far a card's reading stands from the contents of a card at
    /// `card`: the card's frame without its padding (`ThemeSpace.compact`)
    /// at the left, top and right, as far down as the contents reach. On
    /// the frame the rows take their places, a card's accessibility element
    /// can report the frame of its contents while the card stays where it
    /// is.
    static func contentsDistance(_ reading: CGRect, _ card: CGRect)
        -> CGFloat
    {
        let inset = ThemeSpace.compact
        return max(
            abs(reading.minX - (card.minX + inset)),
            abs(reading.minY - (card.minY + inset)),
            abs(reading.maxX - (card.maxX - inset)),
            reading.maxY > card.maxY - inset
                ? reading.maxY - card.maxY + inset : 0
        )
    }

    /// How far apart two frames are: the farthest any of their edges moved.
    static func distance(_ a: CGRect, _ b: CGRect) -> CGFloat {
        max(
            abs(a.minX - b.minX),
            abs(a.minY - b.minY),
            abs(a.maxX - b.maxX),
            abs(a.maxY - b.maxY)
        )
    }

    static func points(_ value: CGFloat) -> String {
        String(format: "%.1f", value)
    }
}

/// Reads a `MotionFrame` on each display frame of the shot display.
@MainActor
final class MotionWatch: NSObject {
    let hosted: HostedMainWindow
    /// The frames read since the watch started or last `record`, up to
    /// the rest that ended the last wait for one.
    private(set) var frames: [MotionFrame] = []
    /// Whether the watch reads the display frames: from its start, and from
    /// each `record`, until a wait for rest sees the grid come to rest.
    private var recording = true
    /// The last frame read before the last `record`.
    private var before: MotionFrame?
    private var link: CADisplayLink?
    private var number = 0
    private var lastReadTime: CFTimeInterval = 0
    /// The grid's scroll area, whose elements alone the watch reads, so
    /// that a reading takes less than a display frame.
    private(set) var grid: AXUIElement
    var origin: CGPoint
    /// The scroll view the `grid` element belongs to: a grid mounted again,
    /// as when the library comes back after another section, is a new one.
    var watchedScroll: NSScrollView?

    init(hosted: HostedMainWindow, on screen: NSScreen) throws {
        self.hosted = hosted
        let listed = try AccessibilityTree.listedWindow(
            hosted.window,
            subject: "the main window"
        )
        grid = try #require(
            Self.element(identified: "album-grid", under: listed.element),
            "no album grid in the main window's accessibility tree"
        )
        origin = listed.origin
        watchedScroll = hosted.scrollView
        super.init()
        let link = screen.displayLink(target: self, selector: #selector(tick))
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    func stop() {
        link?.invalidate()
        link = nil
    }

    static func element(
        identified identifier: String,
        under element: AXUIElement
    ) -> AXUIElement? {
        let reader = AccessibilityTree.Reader.self
        if (try? reader.string(element, kAXIdentifierAttribute)) == identifier {
            return element
        }
        let children =
            (try? reader.children(of: element, subject: "the main window"))
            ?? []
        for child in children {
            if let found = Self.element(identified: identifier, under: child) {
                return found
            }
        }
        return nil
    }

    /// Forgets the frames read so far and reads each frame from now on,
    /// until the grid comes to rest again.
    func record() {
        before = frames.last
        frames.removeAll()
        recording = true
    }

    @objc
    private func tick(_ link: CADisplayLink) {
        number += 1
        guard recording else { return }
        let began = CACurrentMediaTime()
        if var frame = read(at: link.timestamp, lasting: link.duration) {
            frame.readTime = lastReadTime
            frames.append(frame)
        }
        lastReadTime = CACurrentMediaTime() - began
        // The frames the checks judge end at the rest: what the grid shows
        // after it belongs to the next toggle.
        if let wait = resting, isResting(afterMotion: wait.afterMotion) {
            recording = false
            endWait(rested: true)
        }
    }

    /// The wait for rest, which the display frames or the time limit end.
    private var resting:
        (afterMotion: Bool, done: CheckedContinuation<Bool, Never>)?

    private func endWait(rested: Bool) {
        guard let wait = resting else { return }
        resting = nil
        wait.done.resume(returning: rested)
    }

    struct NoRest: Error, CustomStringConvertible {
        let frames: Int
        /// What changed between the last frames the watch read.
        let changes: [String]
        /// What the last frame shows, for a wait whose frames never changed.
        let last: String
        var description: String {
            "the grid did not come to rest within \(LibrarySidePaneMotionTests.runAtMost) (\(frames) frames); the last frames changed: \(changes.joined(separator: " / ")); the last frame shows \(last)"
        }
    }

    private func read(
        at time: CFTimeInterval,
        lasting frameDuration: CFTimeInterval
    ) -> MotionFrame? {
        guard let scrollView = hosted.scrollView else { return nil }
        guard findGrid(of: scrollView) else { return nil }
        let clip = scrollView.contentView
        let documentHeight = scrollView.documentView?.frame.height ?? 0
        // The grid's visible area in the accessibility tree's points, from
        // the window's top-left.
        let visible = clip.convert(clip.bounds, to: nil)
        let view = CGRect(
            x: visible.minX,
            y: hosted.window.frame.height - visible.maxY,
            width: visible.width,
            height: visible.height
        )
        var found = Found()
        collect(grid, parentFrame: nil, into: &found, view: view)
        let cards = found.cards.sorted {
            ($0.frame.minY, $0.frame.minX, $0.words)
                < ($1.frame.minY, $1.frame.minX, $1.words)
        }
        return MotionFrame(
            number: number,
            time: time,
            frameDuration: frameDuration,
            offset: clip.bounds.origin.y,
            end: max(0, documentHeight - clip.bounds.height),
            contentHeight: documentHeight,
            visibleHeight: clip.bounds.height,
            visibleWidth: clip.bounds.width,
            cards: cards,
            detailTop: found.detailTop,
            detail: found.detail,
            detailTitle: found.detailTitle,
            slotHeight: fullWidthSlot(in: scrollView)?.frame.height,
            slotTop: fullWidthSlot(in: scrollView)
                .map {
                    $0.frame.minY - clip.bounds.origin.y
                },
            failedReads: found.failedReads,
            built: found.built
        )
    }

    /// What a reading found in view: the album cards, each once, and the
    /// top of the detail's first track row.
    private struct Found {
        var cards: [MotionFrame.Card] = []
        var reached: Set<String> = []
        var detailTop: CGFloat?
        var detail: CGRect?
        var detailTitle: String?
        var failedReads = 0
        /// Every card the tree holds, in view or not.
        var built: [MotionFrame.Card] = []

        /// `read`'s value, or nil after counting its failure: an element
        /// whose view went away while the watch read the tree.
        mutating func value<T>(_ read: () throws -> T?) -> T? {
            do { return try read() }
            catch {
                failedReads += 1
                return nil
            }
        }
    }

    /// The album cards under `element` in view, and the top of the first
    /// track row of the open album's detail in view: each card is the
    /// element that holds its title, and a track row's title starts with
    /// "Track ".
    /// `frame`, in the accessibility tree's points, in points from the top
    /// left of `view`, the grid's visible area.
    private func placed(_ frame: CGRect, in view: CGRect) -> CGRect {
        frame.offsetBy(dx: -origin.x - view.minX, dy: -origin.y - view.minY)
    }

    private func collect(
        _ element: AXUIElement,
        parentFrame: CGRect?,
        into found: inout Found,
        view: CGRect,
        inDetail: Bool = false
    ) {
        let reader = AccessibilityTree.Reader.self
        let frame = found.value { try reader.frame(of: element) }
        let role = found.value { try reader.string(element, kAXRoleAttribute) }
        let text =
            role == kAXStaticTextRole
            ? found.value { try reader.string(element, kAXValueAttribute) }
            : nil
        let isDetail =
            found.value({ try reader.string(element, kAXIdentifierAttribute) })
            == "album-detail"
        if found.detail == nil, isDetail, let frame {
            found.detail = placed(frame, in: view)
        }
        if let words = text, words.hasPrefix("Track "), let frame {
            let top = frame.minY - origin.y - view.minY
            if top >= 0, top < view.height {
                found.detailTop = min(found.detailTop ?? top, top)
            }
            return
        }
        // The detail's header names its album as a card does.
        if let words = text, words.hasPrefix("Album Title "), inDetail {
            found.detailTitle = found.detailTitle ?? words
            return
        }
        if let words = text, words.hasPrefix("Album Title "),
            let card = parentFrame
        {
            let placed = placed(card, in: view)
            // A card whose view the layout has not placed yet has no frame
            // to judge.
            guard placed.minY.isFinite, placed.maxY.isFinite else {
                found.failedReads += 1
                return
            }
            found.built.append(.init(words: words, frame: placed))
            if placed.maxY > 0, placed.minY < view.height,
                found.reached.insert(words).inserted
            {
                found.cards.append(.init(words: words, frame: placed))
            }
            return
        }
        let children =
            found.value {
                try reader.children(of: element, subject: "the main window")
            } ?? []
        for child in children {
            collect(
                child,
                parentFrame: frame,
                into: &found,
                view: view,
                inDetail: inDetail || isDetail
            )
        }
    }

    /// Returns once the frames have read the same for `restFor`, after a
    /// frame that differs from the first one when `afterMotion`. Fails after
    /// `runAtMost`.
    func untilRest(afterMotion: Bool) async throws {
        if isResting(afterMotion: afterMotion) {
            recording = false
            return
        }
        let limit = Task { @MainActor [weak self] in
            try await Task.sleep(for: LibrarySidePaneMotionTests.runAtMost)
            self?.endWait(rested: false)
        }
        defer { limit.cancel() }
        let rested = await withCheckedContinuation { done in
            resting = (afterMotion, done)
        }
        if !rested {
            let last = Array(frames.suffix(4))
            throw NoRest(
                frames: frames.count,
                changes: zip(last, last.dropFirst())
                    .map { $1.change(from: $0) },
                last: last.last.map {
                    "offset \(MotionCheck.points($0.offset)) of \(MotionCheck.points($0.end)), the detail \($0.detail.map(MotionCheck.rect) ?? "out of view") titled \($0.detailTitle ?? "nothing"), \($0.cards.count) cards"
                } ?? "nothing"
            )
        }
    }

    private func isResting(afterMotion: Bool) -> Bool {
        guard let last = frames.last,
            let first = frames.reversed()
                .prefix(while: { $0.showsSame(as: last) })
                .last,
            last.time - first.time >= LibrarySidePaneMotionTests.restFor
        else { return false }
        // After a toggle, the frames moved before they came to rest, from
        // the frame before the toggle on: a change can show on the first
        // frame recorded.
        return !afterMotion
            || ([before].compactMap { $0 } + frames)
                .contains { !$0.showsSame(as: last) }
    }
}

extension MotionWatch {
    /// Whether the watch reads the grid of `scrollView`: it finds the grid's
    /// accessibility element again when the grid is a new one.
    func findGrid(of scrollView: NSScrollView) -> Bool {
        if scrollView === watchedScroll { return true }
        guard
            let listed = try? AccessibilityTree.listedWindow(
                hosted.window,
                subject: "the main window"
            ),
            let found = Self.element(
                identified: "album-grid",
                under: listed.element
            )
        else { return false }
        grid = found
        origin = listed.origin
        watchedScroll = scrollView
        return true
    }
}

extension MotionWatch {
    /// The grid's slot across the row, the open album's detail.
    func fullWidthSlot(in scrollView: NSScrollView) -> NSView? {
        scrollView.documentView?.subviews
            .filter {
                $0.frame.width > scrollView.contentView.bounds.width * 0.5
            }
            .max { $0.frame.height < $1.frame.height }
    }
}
