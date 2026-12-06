#if DEBUG
    import AppKit

    extension AlbumGridDocumentView {
        /// Gives the test's motion recording the facts of the layout pass
        /// that just ran: the scroll offset, the shift, whether a motion
        /// runs, and each slot's frame in points from the window's top left.
        func recordPass(began: CFTimeInterval) {
            guard let recorder, let window,
                let viewport, let scroll = enclosingScrollView
            else { return }
            func fromTop(_ inWindow: CGRect) -> CGRect {
                CGRect(
                    x: inWindow.minX,
                    y: window.frame.height - inWindow.maxY,
                    width: inWindow.width,
                    height: inWindow.height
                )
            }
            let visible = scroll.convert(scroll.contentView.frame, to: nil)
            // What the grid keeps where it is on screen.
            var anchor = ""
            switch viewport.state.anchor?.shows {
            case .album(let albumId, _, _, _): anchor = "album \(albumId)"
            case .detail: anchor = "detail"
            case .placeholder, nil: break
            }
            recorder.pass(
                MotionRecorder.Pass(
                    time: CACurrentMediaTime(),
                    seconds: CACurrentMediaTime() - began,
                    offset: scroll.contentView.bounds.origin.y,
                    shift: viewport.shift(),
                    motion: motion != nil,
                    visible: fromTop(visible),
                    anchor: anchor,
                    content: bounds.height,
                    heading: nil,
                    slots: Dictionary(
                        uniqueKeysWithValues: slots.map {
                            (
                                "\($0.key)",
                                fromTop(convert($0.value.frame, to: nil))
                            )
                        }
                    ),
                    opacities: Dictionary(
                        uniqueKeysWithValues: slots.map {
                            ("\($0.key)", Double($0.value.alphaValue))
                        }
                    ),
                    contentHeights: Dictionary(
                        uniqueKeysWithValues: slots.filter { $0.key.isDetail }
                            .map {
                                ("\($0.key)", Double($0.value.contentHeight))
                            }
                    ),
                    stack: stackNames()
                )
            )
        }

        private func stackNames() -> [String] {
            subviews.compactMap { view in
                if let slot = slots.first(where: { $0.value === view }) {
                    return "\(slot.key)"
                }
                if let shadow = panelShadows.first(where: { $0.value === view })
                {
                    return "shadow \(shadow.key)"
                }
                return nil
            }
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
                UiTestEvent.gridReady.emit(to: recorder)
            }
        }
    }
#endif
