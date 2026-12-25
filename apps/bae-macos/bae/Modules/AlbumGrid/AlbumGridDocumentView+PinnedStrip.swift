import AppKit
import BaeKit
import SwiftUI

/// The pinned strip's view, and what it shows.
struct AlbumGridPinnedStrip {
    var view: AlbumGridSlotView?
    var sectionId: String?
    /// The input the strip drew.
    var input = -1
    /// What the last pass placed the strip from, which a scroll that runs no
    /// pass places it from again.
    var last: Placement?

    /// What the strip is placed from.
    struct Placement {
        let drawn: AlbumGridDrawn?
        let input: AlbumGridInput
    }
}

extension AlbumGridDocumentView {
    /// Ends the pass: places the pinned strip, then starts the springs of the
    /// change that the pass began, the grid's own or the side pane's, which
    /// move the strip with the slots.
    func finishPass(
        input: AlbumGridInput,
        viewport: AlbumGridViewport,
        edges: [AlbumGridLayerPlace]
    ) {
        placePinnedStrip(
            drawn: viewport.drawn,
            input: input,
            viewport: viewport
        )
        if let start {
            self.start = nil
            layOutSlots()
            startSprings(start, edges: edges)
        }
    }

    /// Lays out the slots and the strip that the pass built or resized, so
    /// that a change begins its springs after their first layout. AppKit
    /// would otherwise lay a new detail's page out, or an open detail's page
    /// at the width the side pane leaves, after the pass and before the
    /// screen gets the springs, and the first frame would show the springs
    /// as far along as that layout took.
    private func layOutSlots() {
        for slot in slots.values {
            slot.view.layoutSubtreeIfNeeded()
        }
        pinned.view?.layoutSubtreeIfNeeded()
    }

    /// Places the pinned strip in the pass that has just placed the slots,
    /// from the scroll offset and the rows: the strip of the artist whose
    /// heading has scrolled past the line under the library's heading, at
    /// that line, or higher when the next artist's heading pushes it up. The
    /// artist's own heading stays in its place, unseen, as the phones' does.
    /// A change of the grid's own moves the strip on its springs with the
    /// slots, from where it stood.
    func placePinnedStrip(
        drawn: AlbumGridDrawn?,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) {
        pinned.last = .init(drawn: drawn, input: input)
        // Where the scroll view stands now: a scroll's step reaches the
        // clip before the grid's own state.
        guard let scrollView = enclosingScrollView else {
            reportBug(
                operation: "place the pinned strip",
                detail: "the grid's document is in no scroll view"
            )
            hidePinnedStrip()
            return
        }
        let offset = scrollView.contentView.bounds.origin.y
        guard let drawn, let height = viewport.heights.pinned,
            let group = drawn.laid.pinned(offset: offset - 0.5)
        else {
            hidePinnedStrip()
            return
        }
        let sections = drawn.names.model.sections
        let section = sections[Int(group.section)]
        let line = offset + albumGridRingReach
        // The last group has no next heading to push the strip.
        let pushed = group.nextTop.map { top -> CGFloat in
            let next = sections[Int(group.section) + 1]
            // Where the next heading stands: where its view does, else
            // where the rows put it.
            let stands =
                slots[.heading(next.id)]?.view.frame.minY
                ?? CGRect(x: 0, y: top, width: 0, height: 0).documentTop
            return stands - height
        }
        let frame = pinnedFrame(
            top: min(line, pushed ?? line),
            height: height,
            metrics: drawn.metrics
        )
        let strip = pinned.view ?? makePinnedStrip()
        if pinned.sectionId != section.id
            || pinned.input != drawnInput
        {
            strip.setRoot(hosted.installed(on: input.strip(section)))
            pinned.sectionId = section.id
            pinned.input = drawnInput
        }
        strip.layoutDirection = direction
        strip.contentWidth = frame.width
        let before = strip.isHidden ? nil : strip.frame
        strip.isHidden = false
        if var start, let before, before != frame {
            start.moves += pinnedMoves(
                of: strip,
                from: before.offsetBy(dx: 0, dy: start.scrolled),
                to: frame
            )
            self.start = start
        }
        else {
            strip.frame = frame
        }
        // The artist's own heading keeps its place under the strip.
        slots[.heading(section.id)]?.view.alphaValue = 0
        stackLayers()
    }

    /// The strip's frame in the document, `top` down it: as wide as the
    /// library's column.
    private func pinnedFrame(
        top: CGFloat,
        height: CGFloat,
        metrics: BridgeAlbumGridMetrics
    ) -> CGRect {
        direction.placed(
            CGRect(
                x: metrics.leadingInset,
                y: top,
                width: metrics.rowWidth
                    + 2 * LibraryContentContainer.horizontalPadding,
                height: height
            ),
            inWidth: 0
        )
    }

    /// Places the strip again at the scroll offset the person has just
    /// scrolled to: a scroll that needs no new rows runs no layout pass, and
    /// the strip moves with the scroll in the turn that scrolls.
    func scrollPinnedStrip() {
        guard let last = pinned.last, let viewport else { return }
        placePinnedStrip(
            drawn: last.drawn,
            input: last.input,
            viewport: viewport
        )
    }

    /// The springs that move the strip from `from` to `to`.
    private func pinnedMoves(
        of strip: AlbumGridSlotView,
        from: CGRect,
        to: CGRect
    ) -> [AlbumGridLayerMove] {
        moves(
            of: strip,
            layers: strip.motionLayers,
            from: (from, 1),
            to: (to, 1)
        )
    }

    private func makePinnedStrip() -> AlbumGridSlotView {
        let strip = AlbumGridSlotView(root: AnyView(EmptyView()))
        strip.pinsHeading = true
        strip.takeFirstClick()
        addSubview(strip)
        pinned.view = strip
        return strip
    }

    /// Takes the strip out of view: no artist's heading has scrolled past
    /// the line.
    private func hidePinnedStrip() {
        pinned.view?.isHidden = true
        pinned.sectionId = nil
    }
}
