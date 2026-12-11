import BaeKit
import BaeKitServices
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness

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
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let seconds = 5.0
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
    private var core: IosServices.AppService? {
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
    private var pending: (link: CADisplayLink, continuation: CheckedContinuation<Void, Never>)?

    func start(_ continuation: CheckedContinuation<Void, Never>) {
        let link = CADisplayLink(target: self, selector: #selector(frame))
        link.add(to: .main, forMode: .common)
        pending = (link, continuation)
    }

    @objc
    private func frame() {
        guard let (link, continuation) = pending else { return }
        link.invalidate()
        pending = nil
        continuation.resume()
    }
}
