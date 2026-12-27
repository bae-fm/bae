import FakeCore
import XCTest

@testable import baeAppTestSupport

extension HostedTestCase {
    /// Runs `change` and checks that the row of `name` stands where it stood.
    @MainActor
    func assertStays(
        _ name: String,
        on screen: HostedScreen,
        _ change: () throws -> Void,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await screen.untilSettled("the list to scroll")
        let before = try await screen.element(.any(containing: name)).frame
        try change()
        try await screen.untilSettled("the list to take the new rows")
        let after = try XCTUnwrap(
            screen.find(.any(containing: name)),
            "\(name) left the screen",
            file: file,
            line: line
        )
        .frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5, file: file, line: line)
    }

    /// Puts a finger down on a row below the middle of the screen.
    @MainActor
    func fingerDown(on screen: HostedScreen) throws -> HostedFinger {
        let window = screen.window
        return try HostedFinger(
            down: CGPoint(x: window.bounds.midX, y: window.bounds.midY + 150),
            in: window
        )
    }

    /// Runs `frame` until the screen has taken what the fake owes it and drawn
    /// a frame with it.
    @MainActor
    func whileAnswersArrive(
        on line: OwedAnswers,
        _ frame: () async throws -> Void
    ) async throws {
        while try FakeSettling.unsettled(line: line, windowWork: nil) != nil {
            try await frame()
        }
        try await frame()
    }

    /// Where each row on screen whose label contains `name` starts.
    @MainActor
    func rowTops(_ name: String, on screen: HostedScreen) -> [String: CGFloat] {
        Dictionary(
            screen.all(.any(containing: name)).map { ($0.label, $0.frame.minY) },
            uniquingKeysWith: min
        )
    }

    /// The label of the first row that starts on screen of those whose label
    /// contains `name`. The top edge cuts the row above it.
    @MainActor
    func topRow(_ name: String, on screen: HostedScreen) throws -> String {
        let scroll = try screen.scrollViewUnderMiddle()
        let edge =
            scroll.convert(scroll.bounds, to: nil).minY + scroll.adjustedContentInset.top
        let tops = rowTops(name, on: screen)
        XCTAssertTrue(tops.values.contains { $0 < edge }, "the top edge cuts no row")
        return try XCTUnwrap(tops.filter { $0.value >= edge }.min { $0.value < $1.value }).key
    }

    /// Checks that each row of `name` still on screen moved from its place in
    /// `before` as `allowed` says, and gives the rows' places now.
    @MainActor
    func assertMoved(
        _ name: String,
        on screen: HostedScreen,
        from before: [String: CGFloat],
        file: StaticString = #filePath,
        line: UInt = #line,
        _ allowed: (CGFloat) -> Bool
    ) throws -> [String: CGFloat] {
        let now = rowTops(name, on: screen)
        let moves = now.compactMap { name, top in
            before[name].map { (name, top - $0) }
        }
        XCTAssertFalse(moves.isEmpty, "no row stayed on screen", file: file, line: line)
        for (name, moved) in moves where !allowed(moved) {
            XCTFail("\(name) moved by \(moved)", file: file, line: line)
        }
        return now
    }
}
