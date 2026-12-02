#if DEBUG
    import AppKit

    extension AlbumGridDocumentView {
        /// Gives the UI test's motion recording the facts of the layout pass
        /// that just ran: the scroll offset, the shift, whether a motion
        /// runs, and each slot's frame in points from the window's top left.
        func recordPass(began: CFTimeInterval) {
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
            // What the grid keeps where it is on screen.
            var anchor = ""
            switch viewport.state.anchor?.shows {
            case .album(let albumId, _, _, _): anchor = "album \(albumId)"
            case .detail: anchor = "detail"
            case .placeholder, nil: break
            }
            recorder.pass([
                "anchor": anchor,
                "time": CACurrentMediaTime(),
                // How long the pass took, in seconds.
                "seconds": CACurrentMediaTime() - began,
                "offset": scroll.contentView.bounds.origin.y,
                "shift": viewport.shift(visibleHeight: visible.height),
                "content": bounds.height,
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

        /// Records the pass that just ran, then tells a UI test what it
        /// shows: that the grid has rows, and that no motion is left to
        /// come to rest, which a change that landed at once never had.
        func recordAndAnnounce(hasRows: Bool, began: CFTimeInterval) {
            recordPass(began: began)
            if let viewport, !viewport.animating, pending == nil {
                viewport.onRest()
            }
            if hasRows, !announcedReady {
                announcedReady = true
                UiTestEvent.gridReady.emit()
            }
        }
    }
#endif
