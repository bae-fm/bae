import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The links to each catalog's page of a release.
@MainActor
@Suite("Record links")
struct MacRecordLinksTests {
    @Test(
        "the links wrap 4 points under the first row, and a click opens a page",
        arguments: [(112.0, true), (400.0, false)]
    )
    func recordLinksWrapOntoASecondLine(width: CGFloat, wraps: Bool)
        async throws
    {
        let musicBrainz = try #require(
            URL(string: "https://example.com/musicbrainz")
        )
        let discogs = try #require(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let counter = ViewWorkCounter()
        let size = NSSize(width: 440, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            MacRecordLinks(records: [
                BridgeReleaseRecord(catalog: .musicBrainz, url: musicBrainz),
                BridgeReleaseRecord(catalog: .discogs, url: discogs),
            ])
            .frame(width: width, alignment: .leading)
            .frame(width: size.width, height: size.height)
            .environment(\.viewWorkCounter, counter)
            .environment(
                \.openURL,
                OpenURLAction {
                    opened.append($0)
                    return .handled
                }
            ),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let links =
                try AccessibilityTree.read(
                    of: window,
                    subject: "record links"
                )
                .nodes.filter { $0.role == NSAccessibility.Role.link.rawValue }
            #expect(links.count == 2, "\(links)")
            let first = try #require(links.first)
            let second = try #require(links.last)
            if wraps {
                #expect(second.y - (first.y + first.height) == 4)
                #expect(second.x == first.x)
            }
            else {
                #expect(second.x - (first.x + first.width) == 12)
                #expect(second.y == first.y)
            }

            counter.startInteraction()
            try HostedInput.click(second, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(opened == [discogs])
            #expect(counter.bodyRuns == [:])
        }
    }
}
