// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
    import BaeKit
    import CoreGraphics
    import Foundation
    import SwiftUI

    /// Where the album grid stands at one moment, in points from the
    /// window's top left: what a layout pass sets, and what a sample reads
    /// on screen.
    public protocol GridFacts: Sendable {
        /// The moment, on `CACurrentMediaTime`'s clock.
        var time: Double { get }
        /// How far the grid's content is scrolled.
        var offset: Double { get }
        /// Whether a motion of the grid runs.
        var motion: Bool { get }
        /// The grid's visible area.
        var visible: CGRect { get }
        /// The height of the grid's content.
        var content: Double { get }
        /// Where the library's heading draws its words, when it shows.
        var heading: CGRect? { get }
        /// Where the pinned strip stands, when it shows.
        var pinned: CGRect? { get }
        /// Each slot's frame, by the slot's name.
        var slots: [String: CGRect] { get }
        /// Each slot's opacity, by the slot's name.
        var opacities: [String: Double] { get }
        /// The slots and the panel shadows ("shadow <slot>") by name, from
        /// the bottom of the stack to the top.
        var stack: [String] { get }
        /// The album's id of each card, by the name of its slot.
        var albums: [String: String] { get }
        /// The name of the open album's detail slot, where the grid has
        /// placed one.
        var openDetail: String? { get }
    }

    extension GridFacts {
        /// The frame record's name of each card that has a place, by the name
        /// of its slot: its album's id. A grid grouped by artist shows an
        /// album under each artist that the album's credits name, and each
        /// further card of one album, from the top, adds its number.
        private var cardNames: [String: String] {
            let placed =
                albums.compactMap { slot, albumId in
                    slots[slot]
                        .map { (slot: slot, albumId: albumId, place: $0) }
                }
                .sorted {
                    ($0.place.minY, $0.place.minX)
                        < ($1.place.minY, $1.place.minX)
                }
            var counts: [String: Int] = [:]
            var names: [String: String] = [:]
            for card in placed {
                let number = counts[card.albumId, default: 0] + 1
                counts[card.albumId] = number
                names[card.slot] =
                    number == 1 ? card.albumId : "\(card.albumId) \(number)"
            }
            return names
        }

        /// The frame record's name of the card in the slot `slot`, which
        /// these facts place.
        public func cardName(ofSlot slot: String) -> String {
            guard let name = cardNames[slot] else {
                preconditionFailure("\(slot) is no card that has a place")
            }
            return name
        }

        /// The opacity of the slot `slot`, which each recorder writes with
        /// the slot's frame.
        public func opacity(ofSlot slot: String) -> Double {
            guard let opacity = opacities[slot] else {
                preconditionFailure("\(slot) has a place and no opacity")
            }
            return opacity
        }

        /// The record of these facts that the grid model's frame checks
        /// judge: each card in the visible area by its name (`cardNames`),
        /// the open album's detail, the tallest detail that closes and still
        /// paints, and the heading, from the visible area's top left.
        public var frame: BridgeAlbumGridFrame {
            func rect(_ place: CGRect) -> BridgeAlbumGridRect {
                BridgeAlbumGridRect(
                    left: place.minX - visible.minX,
                    top: place.minY - visible.minY,
                    width: place.width,
                    height: place.height
                )
            }
            let cards = cardNames.compactMap {
                slot,
                name -> (String, BridgeAlbumGridFrameCard)? in
                guard let place = slots[slot], place.intersects(visible)
                else { return nil }
                return (
                    name,
                    BridgeAlbumGridFrameCard(
                        rect: rect(place),
                        opacity: opacity(ofSlot: slot)
                    )
                )
            }
            // A closing detail fades out on the spring that shrinks it. Past
            // the spring's end it paints nothing, while its layer's height
            // passes below 0, which Core Animation reads back as a height
            // above 0.
            let closing =
                slots.filter { name, _ in
                    name.hasPrefix("detail") && name != openDetail
                        && opacity(ofSlot: name) > 0
                }
                .values.max { $0.height < $1.height }
            return BridgeAlbumGridFrame(
                offset: offset,
                contentHeight: content,
                viewWidth: visible.width,
                viewHeight: visible.height,
                cards: Dictionary(uniqueKeysWithValues: cards),
                detail: openDetail.flatMap { slots[$0] }.map(rect),
                closing: closing.map(rect),
                heading: heading.map(rect)
            )
        }
    }

    extension MotionRecorder {
        /// A step of the side pane as it opens.
        public enum PaneStep: Sendable, Equatable {
            /// The display came to the frame after the one that starts the
            /// slide.
            case slideShown
            /// The pane's content mounted.
            case contentMounted
        }

        /// The fills of the window that moved on the compositor with the side
        /// pane: how many, and when their springs began.
        struct FillSlide: Sendable {
            let count: Int
            let begin: SpringBegin
        }

        /// The spring of the motion that runs at a pass, and when it began.
        public struct PassSpring: Sendable {
            let begin: SpringBegin
            /// The spring every animation of the motion runs on.
            public let spring: Spring

            /// When the spring began, on `CACurrentMediaTime`'s clock. A
            /// side pane's spring has a time once Core Animation has
            /// committed it, which a test waits for before it reads this.
            public var start: Double {
                guard let time = begin.time else {
                    preconditionFailure("the spring has not begun")
                }
                return time
            }

            public init(begin: SpringBegin, spring: Spring) {
                self.begin = begin
                self.spring = spring
            }
        }

        /// One layout pass of the album grid: the facts it set. The frames
        /// the person sees are drawn from these.
        public struct Pass: GridFacts {
            public let time: Double
            public let offset: Double
            public let motion: Bool
            /// The running motion's spring, nil when no motion runs.
            public let spring: PassSpring?
            public let visible: CGRect
            /// What the grid keeps where it is on screen: "album <id>" or
            /// "detail", empty for none.
            public let anchor: String
            public let content: Double
            public var heading: CGRect?
            public let pinned: CGRect?
            public let slots: [String: CGRect]
            public let opacities: [String: Double]
            /// The height each detail slot's content lays out at, by the
            /// slot's name.
            let contentHeights: [String: Double]
            public let stack: [String]
            public let albums: [String: String]
            public let openDetail: String?

            public init(
                time: Double,
                offset: Double,
                motion: Bool,
                spring: PassSpring?,
                visible: CGRect,
                anchor: String,
                content: Double,
                heading: CGRect? = nil,
                pinned: CGRect?,
                slots: [String: CGRect],
                opacities: [String: Double],
                contentHeights: [String: Double],
                stack: [String],
                albums: [String: String],
                openDetail: String?
            ) {
                self.time = time
                self.offset = offset
                self.motion = motion
                self.spring = spring
                self.visible = visible
                self.anchor = anchor
                self.content = content
                self.heading = heading
                self.pinned = pinned
                self.slots = slots
                self.opacities = opacities
                self.contentHeights = contentHeights
                self.stack = stack
                self.albums = albums
                self.openDetail = openDetail
            }
        }

        /// What the window showed of the album grid at one display frame,
        /// read from the presentation layers: the place and opacity at which
        /// the screen draws each slot, whatever layout pass or animation put
        /// it there.
        public struct Sample: GridFacts {
            public let time: Double
            public let offset: Double
            public let motion: Bool
            public let visible: CGRect
            public let content: Double
            public var heading: CGRect?
            public let pinned: CGRect?
            public let slots: [String: CGRect]
            public let opacities: [String: Double]
            public let stack: [String]
            public let albums: [String: String]
            public let openDetail: String?

            public init(
                time: Double,
                offset: Double,
                motion: Bool,
                visible: CGRect,
                content: Double,
                heading: CGRect? = nil,
                pinned: CGRect?,
                slots: [String: CGRect],
                opacities: [String: Double],
                stack: [String],
                albums: [String: String],
                openDetail: String?
            ) {
                self.time = time
                self.offset = offset
                self.motion = motion
                self.visible = visible
                self.content = content
                self.heading = heading
                self.pinned = pinned
                self.slots = slots
                self.opacities = opacities
                self.stack = stack
                self.albums = albums
                self.openDetail = openDetail
            }
        }

        /// An event the app announced, and how many passes the grid had
        /// recorded by then.
        public struct Announcement: Sendable {
            public let event: UiTestEvent
            public let passes: Int
        }

        /// One tick of the window's clock, which the display link calls once
        /// for each display frame: when it began, how long its followers took
        /// to move and lay out the window, and the display frame the link
        /// gave it.
        struct Tick: Sendable {
            let began: Double
            let seconds: Double
            /// The display frame's length, in seconds.
            let frame: Double
        }

        /// One picture of the window: its pixels as the stream gave them,
        /// `height` rows of `stride` bytes, each pixel four bytes of blue,
        /// green, red and an unused byte, compressed with LZ4 in `lz4`
        /// (`image()` reads them).
        struct Frame: Sendable {
            public let time: Double
            let lz4: Data
            let width: Int
            let height: Int
            let stride: Int
        }

        /// The pictures of the window that the recorder keeps.
        enum Pictures {
            /// The most bytes that the compressed pictures of one stretch
            /// may take.
            static let cap = 256_000_000

            /// Outside a stretch: the newest picture, once there is one.
            case newest(Frame?)
            /// In a stretch: the picture that was the newest as the stretch
            /// began, and each one since, oldest first.
            case stretch([Frame])
            /// In a stretch whose pictures passed the cap: the newest
            /// picture, and the bytes of the stretch's pictures so far.
            case pastCap(newest: Frame, bytes: Int)

            var frames: [Frame] {
                switch self {
                case .newest(let frame): frame.map { [$0] } ?? []
                case .stretch(let frames): frames
                case .pastCap(let newest, _): [newest]
                }
            }

            mutating func add(_ frame: Frame) {
                switch self {
                case .newest:
                    self = .newest(frame)
                case .stretch(var frames):
                    frames.append(frame)
                    let bytes = frames.reduce(0) { $0 + $1.lz4.count }
                    self =
                        bytes > Self.cap
                        ? .pastCap(newest: frame, bytes: bytes)
                        : .stretch(frames)
                case .pastCap(_, let bytes):
                    self = .pastCap(
                        newest: frame,
                        bytes: bytes + frame.lz4.count
                    )
                }
            }

            mutating func beginStretch() throws {
                guard case .newest = self else { throw StretchRuns() }
                self = .stretch(frames)
            }

            mutating func endStretch() {
                self = .newest(frames.last)
            }
        }

        /// A test began a stretch of pictures inside another one.
        struct StretchRuns: Error, CustomStringConvertible {
            var description: String {
                "a stretch of the window's pictures runs already"
            }
        }
    }
#endif
