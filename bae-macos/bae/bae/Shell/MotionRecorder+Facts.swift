// periphery:ignore:all - baeAppTests makes the recorder, starts and stops it
// and reads what it records.
#if DEBUG
    import CoreGraphics
    import Foundation

    extension MotionRecorder {
        /// One layout pass of the album grid, in points from the window's top
        /// left. The frames the person sees are drawn from these.
        struct Pass: Sendable {
            let time: Double
            /// How long the pass took, in seconds.
            let seconds: Double
            let offset: Double
            let shift: Double
            let motion: Bool
            let visible: CGRect
            /// What the grid keeps where it is on screen: "album <id>" or
            /// "detail", empty for none.
            let anchor: String
            /// The height of the grid's content.
            let content: Double
            /// Where the library's heading draws its words, when it shows.
            var heading: CGRect?
            /// Each slot's frame, by the slot's name.
            let slots: [String: CGRect]
            /// Each slot's opacity, by the slot's name.
            let opacities: [String: Double]
            /// The height each detail slot's content lays out at, by the
            /// slot's name.
            let contentHeights: [String: Double]
            /// The slots and the panel shadows ("shadow <slot>") by name, from
            /// the bottom of the stack to the top.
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
