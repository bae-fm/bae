import Testing

@testable import MacServices

/// How far the library's heading collapses over scrolling content: 1:1
/// scrubbing at the top of the content and compact everywhere below it.
@Suite("HeaderCollapse")
struct HeaderCollapseTests {
    @Test("at the top, the collapse tracks the offset 1:1")
    func tracksOffsetInZone() {
        let distance = HeaderCollapse.trackDistance
        #expect(HeaderCollapse.progress(atOffset: 0) == 0)
        #expect(HeaderCollapse.progress(atOffset: distance / 4) == 0.25)
        #expect(HeaderCollapse.progress(atOffset: distance / 2) == 0.5)
        #expect(HeaderCollapse.progress(atOffset: distance) == 1)
    }

    @Test("deep in the content, the heading is compact")
    func compactDeep() {
        #expect(HeaderCollapse.progress(atOffset: 200) == 1)
        #expect(HeaderCollapse.progress(atOffset: 800) == 1)
    }
}
