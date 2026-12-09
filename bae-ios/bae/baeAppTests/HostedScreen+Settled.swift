import BaeKit
import UIKit
import XCTest

@testable import bae

/// What a hosted test failed to wait for: the app did not settle in time.
struct Unsettled: Error, CustomStringConvertible {
    let what: String
    let seconds: Double
    let busy: String

    var description: String {
        "waited \(seconds) s for \(what); at the end, \(busy)"
    }
}

extension HostedScreen {
    /// The one wait for what an interaction did: returns once the app has
    /// settled (`Settled`) and `condition` holds, or fails naming `what` and
    /// what still ran when `seconds` have passed first.
    ///
    /// The wait reads the app after each display frame, at the next idle of
    /// the main run loop: a Core Animation animation runs, and core hands a
    /// change to its reads, off the main thread, with nothing that wakes the
    /// main run loop, so a frame wakes it. An idle can come with main-actor
    /// work still queued, so the app has settled once two readings in a row
    /// find nothing running, and `condition` is read then.
    func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var calm = 0
        var busy = "the app had not been read"
        while true {
            if ContinuousClock.now >= end {
                let failure = Unsettled(what: what(), seconds: seconds, busy: busy)
                XCTFail("\(failure)", file: file, line: line)
                throw failure
            }
            await nextFrame()
            try await Wait.nextIdle(before: end, file: file, line: line)
            window.layoutIfNeeded()
            if let running = Settled.unsettled(windows: shownWindows, core: core) {
                busy = running
                calm = 0
                continue
            }
            calm += 1
            guard calm >= 2 else { continue }
            if try autoreleasepool(invoking: condition) { return }
            busy = "the app had settled, and the condition did not hold"
        }
    }

    /// The windows over the app's own that this screen shows, its menus'
    /// and sheets' included.
    private var shownWindows: [UIWindow] {
        (window.windowScene?.windows ?? [window])
            .filter { !$0.isHidden && $0.windowLevel >= window.windowLevel }
    }

    /// The open library's service, nil where the screen reads fixtures.
    private var core: bae.AppService? {
        if case .libraryOpen(let service) = HostedApp.holder.screen {
            return service
        }
        return nil
    }

    /// Returns at the next display frame of the window.
    private func nextFrame() async {
        let tick = FrameTick()
        await withCheckedContinuation { continuation in
            tick.start(continuation)
        }
    }
}

/// A display link that resumes one continuation at its first frame.
@MainActor
private final class FrameTick {
    private var link: CADisplayLink?
    private var continuation: CheckedContinuation<Void, Never>?

    func start(_ continuation: CheckedContinuation<Void, Never>) {
        self.continuation = continuation
        let link = CADisplayLink(target: self, selector: #selector(frame))
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    @objc
    private func frame() {
        link?.invalidate()
        link = nil
        continuation?.resume()
        continuation = nil
    }
}
