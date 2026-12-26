// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
    import BaeKit
    import CoreGraphics
    import Foundation
    import SwiftUI

    extension MotionRecorder {
        /// Where the album grid stands at one moment, in points from the
        /// window's top left: what a layout pass sets, and what a sample
        /// reads on screen.
        public struct Facts: Sendable {
            /// The moment, on `CACurrentMediaTime`'s clock.
            public let time: Double
            /// How far the grid's content is scrolled.
            public let offset: Double
            /// Whether a motion of the grid runs.
            public let motion: Bool
            /// The grid's visible area.
            public let visible: CGRect
            /// The height of the grid's content.
            public let content: Double
            /// Where the library's heading draws its words, when it shows.
            public var heading: CGRect?
            /// Where the pinned strip stands, when it shows.
            public let pinned: CGRect?
            /// Each slot's frame, by the slot's name.
            public let slots: [String: CGRect]
            /// Each slot's opacity, by the slot's name.
            public let opacities: [String: Double]
            /// The slots and the panel shadows ("shadow <slot>") by name,
            /// from the bottom of the stack to the top.
            public let stack: [String]
            /// The album's id of each card, by the name of its slot.
            public let albums: [String: String]
            /// The name of the open album's detail slot, where the grid has
            /// placed one.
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
    }

    /// A record of the grid's facts, each of which it gives under its name in
    /// `MotionRecorder.Facts`.
    @dynamicMemberLookup
    public protocol GridFacts: Sendable {
        var facts: MotionRecorder.Facts { get set }
    }

    extension GridFacts {
        public subscript<Value>(
            dynamicMember path: KeyPath<MotionRecorder.Facts, Value>
        ) -> Value {
            facts[keyPath: path]
        }

        public subscript<Value>(
            dynamicMember path: WritableKeyPath<MotionRecorder.Facts, Value>
        ) -> Value {
            get { facts[keyPath: path] }
            set { facts[keyPath: path] = newValue }
        }
    }

    extension GridFacts {
        /// The frame record's name of each card that has a place, by the name
        /// of its slot: its album's id. A grid grouped by artist shows an
        /// album under each artist that the album's credits name, and each
        /// further card of one album, from the top, adds its number.
        private var cardNames: [String: String] {
            let placed =
                facts.albums
                .compactMap { slot, albumId in
                    facts.slots[slot]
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
            guard let opacity = facts.opacities[slot] else {
                preconditionFailure("\(slot) has a place and no opacity")
            }
            return opacity
        }

        /// The record of these facts that the grid model's frame checks
        /// judge: each card in the visible area by its name (`cardNames`),
        /// the open album's detail, the tallest detail that closes and still
        /// paints, and the heading, from the visible area's top left.
        public var frame: BridgeAlbumGridFrame {
            func rect(_ place: CGRect) -> BridgeRect {
                BridgeRect(
                    left: place.minX - facts.visible.minX,
                    top: place.minY - facts.visible.minY,
                    width: place.width,
                    height: place.height
                )
            }
            let cards = cardNames.compactMap {
                slot,
                name -> (String, BridgeFrameItem)? in
                guard let place = facts.slots[slot],
                    place.intersects(facts.visible)
                else { return nil }
                return (
                    name,
                    BridgeFrameItem(
                        rect: rect(place),
                        opacity: opacity(ofSlot: slot)
                    )
                )
            }
            let closing =
                facts.slots
                .filter { name, _ in
                    name.hasPrefix("detail") && name != facts.openDetail
                        && opacity(ofSlot: name) > 0
                }
                .values.max { $0.height < $1.height }
            return BridgeAlbumGridFrame(
                view: BridgeFrame(
                    offset: facts.offset,
                    contentHeight: facts.content,
                    viewWidth: facts.visible.width,
                    viewHeight: facts.visible.height,
                    items: Dictionary(uniqueKeysWithValues: cards)
                ),
                detail: facts.openDetail.flatMap { facts.slots[$0] }.map(rect),
                closing: closing.map(rect),
                heading: facts.heading.map(rect)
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

            /// When the spring began, on `CACurrentMediaTime`'s clock: known
            /// once Core Animation has started it, which a test waits for
            /// before it reads this.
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
            public var facts: Facts
            /// The running motion's spring, nil when no motion runs.
            public let spring: PassSpring?
            /// What the grid keeps where it is on screen: "album <id>" or
            /// "detail", empty for none.
            public let anchor: String
            /// The height each detail slot's content lays out at, by the
            /// slot's name.
            let contentHeights: [String: Double]

            public init(
                facts: Facts,
                spring: PassSpring?,
                anchor: String,
                contentHeights: [String: Double]
            ) {
                self.facts = facts
                self.spring = spring
                self.anchor = anchor
                self.contentHeights = contentHeights
            }
        }

        /// What the window showed of the album grid at one display frame,
        /// read from the presentation layers: the place and opacity at which
        /// the screen draws each slot, whatever layout pass or animation put
        /// it there.
        public struct Sample: GridFacts {
            public var facts: Facts

            public init(facts: Facts) {
                self.facts = facts
            }
        }

        /// Why a call of a grid's sampling display link gave no sample.
        public enum NoSample: Error {
            /// Core Animation has not told when a running motion's springs
            /// began.
            case springBeginUnknown
            /// The window has not displayed the scroll view or the document.
            case notDisplayed
            /// The window has not committed the clock that gives a sample its
            /// time.
            case clockNotCommitted
            /// The grid or the heading cannot be placed on screen, which the
            /// recorder's failure says.
            case unreadable
        }

        /// A call of a grid's sampling display link.
        struct SampleCall: Sendable {
            /// When the link called, on `CACurrentMediaTime`'s clock.
            let time: CFTimeInterval
            /// Why the call gave no sample; nil when it gave one.
            let missing: NoSample?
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
