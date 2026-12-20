// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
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
                stack: [String]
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
                stack: [String]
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
        /// green, red and an unused byte, compressed with LZ4 in `file`
        /// (`image()` reads them).
        struct Frame: Sendable {
            public let time: Double
            let file: URL
            let width: Int
            let height: Int
            let stride: Int
        }
    }
#endif
