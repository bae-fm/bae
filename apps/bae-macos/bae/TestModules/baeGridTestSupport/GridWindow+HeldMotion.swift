import AppKit
import FakeCore
import Foundation
import QuartzCore
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import BaeKitViews
@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

/// Motions of the window whose time the test sets.
extension GridWindow {
    /// The window's `holdingMotion`. The grid takes no sample of a motion
    /// that Core Animation has not started, so a test that reads samples calls
    /// `startMotions` first.
    func holdingMotion(
        _ body: (NSWindow.HeldClock) async throws -> Void
    ) async throws {
        try await window.holdingMotion(body)
    }

    /// Returns once `shows` holds and the app has each answer it asked for,
    /// an opening detail's cover among them, handing on the answers the fake
    /// core owes one at a time: a wait while a motion holds the clock, which
    /// `settled` cannot end. A count that starts next therefore counts no
    /// work of a load that was under way before it.
    func handingOnAnswers(
        file: StaticString = #filePath,
        line: UInt = #line,
        until shows: @MainActor () throws -> Bool
    ) async throws {
        let answers = try #require(fake, "the window has no fake core").line
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: file,
            line: line
        ) {
            try FakeSettling.unsettled(line: answers, windowWork: nil) == nil
                && shows()
        }
    }

    /// The slots of the details that are closing.
    func closingDetailSlots() throws -> [AlbumGridSlotView] {
        let document = try #require(
            window.contentView?
                .firstDescendant(ofType: AlbumGridDocumentView.self),
            "the window has no grid"
        )
        return document.subviews.compactMap { $0 as? AlbumGridSlotView }
            .filter { $0.detailHost?.departure.isLeaving == true }
    }

    /// Waits for a sample that shows a motion, taken after `advanced`, when
    /// the test moved the held clock on in the motion that runs on `spring`.
    /// When the wait runs out, its failure says why no such sample came.
    func sampleOfMotion(
        _ what: String,
        on spring: MotionRecorder.PassSpring,
        after advanced: CFTimeInterval,
        within seconds: Double = 5
    ) async throws {
        try await Wait.until(
            "\(what) (\(whyNoSample(on: spring, after: advanced)))",
            within: seconds
        ) {
            guard let sample = recording.samples().last else { return false }
            return sample.motion && sample.time > advanced
        }
    }

    /// What the grid's recording knows now about the samples of the motion
    /// that runs on `spring`, against the time `advanced` of the clock's step.
    private func whyNoSample(
        on spring: MotionRecorder.PassSpring,
        after advanced: CFTimeInterval
    ) -> String {
        func fromAdvance(_ time: CFTimeInterval) -> String {
            let side = time > advanced ? "after" : "before"
            let milliseconds = String(
                format: "%.1f",
                abs(time - advanced) * 1000
            )
            return "\(milliseconds) ms \(side) the advance"
        }

        let begin = spring.begin.time == nil ? "unknown" : "known"

        let call: String
        if let last = recorder.lastSampleCall {
            let read =
                last.missing.map { "read no sample, because \(reason($0))" }
                ?? "read a sample"
            call = "last called \(fromAdvance(last.time)) and \(read)"
        }
        else {
            call = "has never called"
        }

        let sample: String
        if let last = recording.samples().last {
            let motion = last.motion ? "a motion" : "no motion"
            sample =
                "the last sample was taken \(fromAdvance(last.time)) and shows \(motion)"
        }
        else {
            sample = "no sample was ever taken"
        }

        let failure =
            recorder.failure.map { "the recorder failed: \($0)" }
            ?? "the recorder has no failure"

        return [
            "the spring's begin time is \(begin)",
            "the grid's display link \(call)",
            sample,
            failure,
        ]
        .joined(separator: "; ")
    }

    private func reason(_ missing: MotionRecorder.NoSample) -> String {
        switch missing {
        case .springBeginUnknown: "a spring's begin time was unknown"
        case .notDisplayed:
            "the window had not displayed the scroll view or the document"
        case .clockNotCommitted:
            "the window had not committed the sample clock"
        case .unreadable: "a place on screen could not be read"
        }
    }
}
