import AppKit
import Testing

@testable import MacComponents
@testable import baeTestSupport

/// The parts of a hosted seek bar a test reads.
@MainActor
struct HostedBar {
    let bar: SeekBarNSView
    let slider: SeekSlider
    let labels: [NSTextField]

    init(in host: NSView) throws {
        let descendants = SnapshotTestSupport.descendants(of: host)
        bar = try #require(
            descendants.compactMap { $0 as? SeekBarNSView }.first
        )
        slider = try #require(
            descendants.compactMap { $0 as? SeekSlider }.first
        )
        labels = descendants.compactMap { $0 as? NSTextField }
    }

    var clocks: [String] { labels.map(\.stringValue) }
}
