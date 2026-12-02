#if DEBUG
    import AppKit

    extension AlbumGridDocumentView {
        /// Gives the UI test's motion recording the facts of the layout pass
        /// that just ran: the scroll offset, the shift, whether a motion
        /// runs, and each slot's frame in points from the window's top left.
        func recordPass() {
            guard let recorder = MotionRecorder.shared, let window,
                let viewport, let scroll = enclosingScrollView
            else { return }
            func place(_ rect: CGRect) -> [Double] {
                let inWindow = convert(rect, to: nil)
                return [
                    inWindow.minX, window.frame.height - inWindow.maxY,
                    inWindow.width, inWindow.height,
                ]
            }
            let visible = scroll.convert(scroll.contentView.frame, to: nil)
            recorder.pass([
                "time": CACurrentMediaTime(),
                "offset": scroll.contentView.bounds.origin.y,
                "shift": viewport.shift(visibleHeight: visible.height),
                "motion": motion != nil,
                "visible": [
                    visible.minX, window.frame.height - visible.maxY,
                    visible.width, visible.height,
                ],
                "slots": Dictionary(
                    uniqueKeysWithValues: slots.map {
                        ("\($0.key)", place($0.value.frame))
                    }
                ),
            ])
        }
    }
#endif
