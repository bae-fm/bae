import UIKit
import XCTest

@testable import ShotsHarness

/// A finger that drags in a hosted window, for a test of what UIKit does with
/// a scroll while the finger moves it and while it coasts after. No code of
/// the app runs such a scroll, so there is none a test could call instead.
///
/// UIKit has no public way to make a touch, so this sets the touch's place and
/// phase through `UITouch`'s private setters and puts it in the application's
/// own touch event, with the IOKit event that UIKit reads a touch's time from.
@MainActor
final class HostedFinger {
    private let window: UIWindow
    private let touch = UITouch()
    private var at: CGPoint

    /// Puts the finger down on `window` at `point`.
    init(down point: CGPoint, in window: UIWindow) throws {
        self.window = window
        at = point
        let view = try XCTUnwrap(window.hitTest(point, with: nil), "no view is at \(point)")
        touch.setValue(window, forKey: "window")
        touch.setValue(view, forKey: "view")
        touch.setValue(1, forKey: "tapCount")
        call(touch, "_setIsFirstTouchForView:", true)
        try send(.began)
    }

    /// Moves the finger `points` up the window in one step, in the display
    /// frame that follows.
    func moveUp(_ points: CGFloat) async throws {
        await DisplayFrames.wait()
        at.y -= points
        try send(.moved)
    }

    func lift() throws {
        try send(.ended)
    }

    private func send(_ phase: UITouch.Phase) throws {
        typealias SetPlace = @convention(c) (NSObject, Selector, CGPoint, Bool) -> Void
        let setPlace = NSSelectorFromString("_setLocationInWindow:resetPrevious:")
        unsafeBitCast(touch.method(for: setPlace), to: SetPlace.self)(
            touch,
            setPlace,
            at,
            phase == .began
        )
        touch.setValue(phase.rawValue, forKey: "phase")
        touch.setValue(ProcessInfo.processInfo.systemUptime, forKey: "timestamp")

        let app = UIApplication.shared
        let event = try XCTUnwrap(
            app.perform(NSSelectorFromString("_touchesEvent"))?.takeUnretainedValue() as? UIEvent,
            "UIKit gives no touch event"
        )
        _ = event.perform(NSSelectorFromString("_clearTouches"))
        let hand = try TouchEvents.hand(at: at, phase: phase)
        _ = touch.perform(NSSelectorFromString("_setHidEvent:"), with: hand)
        _ = event.perform(NSSelectorFromString("_setHIDEvent:"), with: hand)
        typealias AddTouch = @convention(c) (NSObject, Selector, UITouch, Bool) -> Void
        let addTouch = NSSelectorFromString("_addTouch:forDelayedDelivery:")
        unsafeBitCast(event.method(for: addTouch), to: AddTouch.self)(
            event,
            addTouch,
            touch,
            false
        )
        app.sendEvent(event)
    }

    private func call(_ object: NSObject, _ name: String, _ value: Bool) {
        typealias SetFlag = @convention(c) (NSObject, Selector, Bool) -> Void
        let selector = NSSelectorFromString(name)
        unsafeBitCast(object.method(for: selector), to: SetFlag.self)(object, selector, value)
    }
}

/// The IOKit events of a finger on a digitizer, which the iOS SDK does not
/// declare.
private enum TouchEvents {
    private typealias MakeHand =
        @convention(c) (
            CFAllocator?, UInt64, UInt32, UInt32, UInt32, UInt32, UInt32, Double, Double,
            Double, Double, Double, Bool, Bool, UInt32
        ) -> Unmanaged<AnyObject>
    private typealias MakeFinger =
        @convention(c) (
            CFAllocator?, UInt64, UInt32, UInt32, UInt32, Double, Double, Double, Double,
            Double, Double, Double, Double, Double, Double, Bool, Bool, UInt32
        ) -> Unmanaged<AnyObject>
    private typealias Append = @convention(c) (AnyObject, AnyObject, UInt32) -> Void
    private typealias SetField = @convention(c) (AnyObject, UInt32, Int32) -> Void

    private static let rangeChanged: UInt32 = 1 << 0
    private static let touchChanged: UInt32 = 1 << 1
    private static let positionChanged: UInt32 = 1 << 2
    private static let handTransducer: UInt32 = 3
    private static let isDisplayIntegrated: UInt32 = 0xB0019

    static func hand(at point: CGPoint, phase: UITouch.Phase) throws -> AnyObject {
        let now = mach_absolute_time()
        let touching = phase != .ended
        let hand = try function("IOHIDEventCreateDigitizerEvent", as: MakeHand.self)(
            nil,
            now,
            handTransducer,
            0,
            0,
            touchChanged,
            0,
            0,
            0,
            0,
            0,
            0,
            false,
            true,
            0
        )
        .takeRetainedValue()
        let change = phase == .moved ? positionChanged : rangeChanged | touchChanged
        let finger = try function(
            "IOHIDEventCreateDigitizerFingerEventWithQuality",
            as: MakeFinger.self
        )(
            nil,
            now,
            1,
            2,
            change,
            point.x,
            point.y,
            0,
            0,
            0,
            5,
            5,
            1,
            1,
            1,
            touching,
            touching,
            0
        )
        .takeRetainedValue()
        let setField = try function("IOHIDEventSetIntegerValue", as: SetField.self)
        setField(hand, isDisplayIntegrated, 1)
        setField(finger, isDisplayIntegrated, 1)
        try function("IOHIDEventAppendEvent", as: Append.self)(hand, finger, 0)
        return hand
    }

    private static func function<Function>(_ name: String, as _: Function.Type) throws
        -> Function
    {
        // RTLD_DEFAULT, which C declares as a cast that Swift cannot import.
        let loaded = UnsafeMutableRawPointer(bitPattern: -2)
        return unsafeBitCast(
            try XCTUnwrap(dlsym(loaded, name), "IOKit has no \(name)"),
            to: Function.self
        )
    }
}
