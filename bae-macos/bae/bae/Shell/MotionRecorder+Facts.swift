// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
    import CoreGraphics
    import Foundation

    /// Where the album grid stands at one moment, in points from the
    /// window's top left: what a layout pass sets, and what a sample reads
    /// on screen.
    protocol GridFacts: Sendable {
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
        enum PaneStep: Sendable, Equatable {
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
            let begin: CFTimeInterval
        }

        /// The spring of the motion that runs at a pass.
        struct PassSpring: Sendable {
            /// When the spring began, on `CACurrentMediaTime`'s clock.
            let start: Double
        }

        /// One layout pass of the album grid: the facts it set. The frames
        /// the person sees are drawn from these.
        struct Pass: GridFacts {
            let time: Double
            let offset: Double
            let motion: Bool
            /// The running motion's spring, nil when no motion runs.
            let spring: PassSpring?
            let visible: CGRect
            /// What the grid keeps where it is on screen: "album <id>" or
            /// "detail", empty for none.
            let anchor: String
            let content: Double
            var heading: CGRect?
            let pinned: CGRect?
            let slots: [String: CGRect]
            let opacities: [String: Double]
            /// The height each detail slot's content lays out at, by the
            /// slot's name.
            let contentHeights: [String: Double]
            let stack: [String]
        }

        /// What the window showed of the album grid at one display frame,
        /// read from the presentation layers: the place and opacity at which
        /// the screen draws each slot, whatever layout pass or animation put
        /// it there.
        struct Sample: GridFacts {
            let time: Double
            let offset: Double
            let motion: Bool
            let visible: CGRect
            let content: Double
            var heading: CGRect?
            let pinned: CGRect?
            let slots: [String: CGRect]
            let opacities: [String: Double]
            let stack: [String]
        }

        /// An event the app announced, and how many passes the grid had
        /// recorded by then.
        struct Announcement: Sendable {
            let event: UiTestEvent
            let passes: Int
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

        /// One picture of the window.
        struct Frame: Sendable {
            let time: Double
            let file: URL
        }
    }
#endif
