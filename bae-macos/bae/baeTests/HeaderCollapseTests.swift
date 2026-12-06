import Testing

@testable import bae

/// Kinematics of the collapsing library header: 1:1 scrubbing at the top of
/// the content, compact everywhere below it, no change once the scroll
/// rests, and hand-off between panes.
@MainActor
@Suite("HeaderCollapse")
struct HeaderCollapseTests {
    /// Feed a sequence of offsets, in order.
    private func feed(_ model: HeaderCollapse, offsets: [Double]) {
        for offset in offsets {
            model.reportScroll(offset: offset)
        }
    }

    @Test("at the top, progress tracks the offset 1:1")
    func tracksOffsetInZone() {
        let model = HeaderCollapse()
        feed(model, offsets: [0])
        #expect(model.progress == 0)
        feed(model, offsets: [HeaderCollapse.trackDistance / 2])
        #expect(model.progress == 0.5)
        feed(model, offsets: [HeaderCollapse.trackDistance])
        #expect(model.progress == 1)
        feed(model, offsets: [HeaderCollapse.trackDistance / 2])
        #expect(model.progress == 0.5)
    }

    @Test("deep in the content, scrolling down stays compact")
    func staysCompactScrollingDownDeep() {
        let model = HeaderCollapse()
        feed(model, offsets: [0, 100, 400, 800])
        #expect(model.progress == 1)
    }

    @Test("scrolling up stays compact until the content nears the top")
    func staysCompactScrollingUpUntilTop() {
        let model = HeaderCollapse()
        feed(model, offsets: [0, 800])
        // A long upward scroll that stops short of the tracking zone must
        // not expand the header.
        feed(model, offsets: [600, 400, 200, HeaderCollapse.trackDistance])
        #expect(model.progress == 1)
        // Only crossing into the zone starts reopening it, 1:1 to the top.
        feed(model, offsets: [HeaderCollapse.trackDistance / 2])
        #expect(model.progress == 0.5)
        feed(model, offsets: [0])
        #expect(model.progress == 0)
    }

    @Test("a scroll that rests mid-scrub leaves the header where it is")
    func restingMidScrubKeepsProgress() {
        let model = HeaderCollapse()
        feed(model, offsets: [0, HeaderCollapse.trackDistance * 0.25])
        #expect(model.progress == 0.25)
    }

    @Test("handing off to a pane resting at its top expands")
    func handOffAtTopExpands() {
        let model = HeaderCollapse()
        feed(model, offsets: [0, 800])
        #expect(model.progress == 1)
        feed(model, offsets: [0])
        #expect(model.progress == 0)
    }

    @Test("a pane that appears at a kept offset sets the collapse at once")
    func appearingAtAKeptOffsetSetsTheCollapse() {
        let model = HeaderCollapse()
        // The pane left behind reported its top, and the pane that appears
        // reports the offset it kept.
        feed(model, offsets: [0])
        feed(model, offsets: [800])
        #expect(model.progress == 1)
        feed(model, offsets: [HeaderCollapse.trackDistance / 4])
        #expect(model.progress == 0.25)
    }

    @Test("a pane that appears at its top expands over a collapsed one")
    func appearingAtTheTopExpands() {
        let model = HeaderCollapse()
        feed(model, offsets: [800])
        let first = KeptScroll()
        model.reportScroll(offset: first.offset)
        #expect(model.progress == 0)
    }

    @Test("a list keeps the offset it reported for when it appears again")
    func aListKeepsItsOffset() {
        let artists = KeptScroll()
        let composers = KeptScroll()
        artists.offset = 300
        #expect(composers.offset == 0)
        let model = HeaderCollapse()
        model.reportScroll(offset: artists.offset)
        #expect(model.progress == 1)
        model.reportScroll(offset: composers.offset)
        #expect(model.progress == 0)
        model.reportScroll(offset: artists.offset)
        #expect(model.progress == 1)
    }
}
