import AppKit
import BaeKit
import SwiftUI

/// The artist group that the strip pins, and where the rows put its heading
/// and the next group's heading.
struct AlbumGridPinnedGroup {
    let section: BridgeLibraryBrowseSection
    /// The next group's heading, which pushes the strip up.
    let next: BridgeLibraryBrowseSection?
}

extension AlbumGridRows {
    /// The group whose heading has scrolled past `line`, a height in the
    /// rows' own coordinates: the last group whose heading's top is above
    /// it. Nil for the flat grid, and before the first heading has
    /// scrolled past. It reads the groups' headings by binary search, so it
    /// goes over no more groups than the view's depth takes.
    func pinnedGroup(
        past line: CGFloat,
        of layout: AlbumGridLayout,
        onMiss: (String) -> Void
    ) -> AlbumGridPinnedGroup? {
        guard case .sections(let groups) = layout.shape.groups else {
            return nil
        }
        let sections = groups.sections
        // The layout and the rows come from one fit, so each group's heading
        // has a slot and a top; a group without one is a bug of the grid's.
        func headingTop(ofGroup group: Int) -> CGFloat? {
            guard let slot = layout.index(showing: .heading(sections[group])),
                let top = top(ofSlot: slot)
            else {
                onMiss("the rows hold no heading of \(sections[group].id)")
                return nil
            }
            return top
        }
        let passed = sections.indices.partitionPoint { group in
            headingTop(ofGroup: group).map { $0 < line - 0.5 } ?? false
        }
        guard passed > 0 else { return nil }
        return AlbumGridPinnedGroup(
            section: sections[passed - 1],
            next: passed < sections.count ? sections[passed] : nil
        )
    }
}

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
        let rows: AlbumGridRows?
        let fit: AlbumGridFit
        let input: AlbumGridInput
    }
}

extension AlbumGridDocumentView {
    /// Ends the pass: places the pinned strip, then starts the springs of the
    /// change that the pass began, the grid's own or the side pane's, which
    /// move the strip with the slots.
    func finishPass(
        rows: AlbumGridRows?,
        fit: AlbumGridFit,
        input: AlbumGridInput,
        viewport: AlbumGridViewport,
        edges: [AlbumGridLayerPlace]
    ) {
        placePinnedStrip(rows: rows, fit: fit, input: input, viewport: viewport)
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
        rows: AlbumGridRows?,
        fit: AlbumGridFit,
        input: AlbumGridInput,
        viewport: AlbumGridViewport
    ) {
        pinned.last = .init(rows: rows, fit: fit, input: input)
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
        guard let rows, let height = viewport.heights.pinned,
            let group = rows.pinnedGroup(
                past: offset,
                of: fit.layout,
                onMiss: {
                    reportBug(operation: "pin an artist's heading", detail: $0)
                }
            )
        else {
            hidePinnedStrip()
            return
        }
        let line = offset + albumGridRingReach
        // The last group has no next heading to push the strip.
        let pushed = group.next
            .flatMap {
                headingTop(of: $0, rows: rows, fit: fit)
            }
            .map { $0 - height }
        let frame = CGRect(
            x: fit.metrics.leadingInset,
            y: min(line, pushed ?? line),
            width: fit.metrics.rowWidth
                + 2 * LibraryContentContainer.horizontalPadding,
            height: height
        )
        let strip = pinned.view ?? makePinnedStrip()
        if pinned.sectionId != group.section.id
            || pinned.input != drawnInput
        {
            strip.setRoot(hosted.installed(on: input.strip(group.section)))
            pinned.sectionId = group.section.id
            pinned.input = drawnInput
        }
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
        slots[.heading(group.section.id)]?.view.alphaValue = 0
        stackLayers()
    }

    /// Where the heading of `section` stands in the document: where its view
    /// stands, else where the rows put it.
    private func headingTop(
        of section: BridgeLibraryBrowseSection,
        rows: AlbumGridRows,
        fit: AlbumGridFit
    ) -> CGFloat? {
        if let shown = slots[.heading(section.id)]?.view {
            return shown.frame.minY
        }
        guard let slot = fit.layout.index(showing: .heading(section)),
            let top = rows.top(ofSlot: slot)
        else {
            reportBug(
                operation: "push the pinned strip",
                detail: "the rows hold no heading of \(section.id)"
            )
            return nil
        }
        return fit.metrics
            .documentFrame(
                CGRect(x: 0, y: top, width: 0, height: 0)
            )
            .minY
    }

    /// Places the strip again at the scroll offset the person has just
    /// scrolled to: a scroll that needs no new rows runs no layout pass, and
    /// the strip moves with the scroll in the turn that scrolls.
    func scrollPinnedStrip() {
        guard let last = pinned.last, let viewport else { return }
        placePinnedStrip(
            rows: last.rows,
            fit: last.fit,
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
            layers: [strip.layer].compactMap(\.self),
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
