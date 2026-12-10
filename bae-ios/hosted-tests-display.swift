// Adds a virtual display beside the Mac's own displays for a run of the iOS
// hosted tests in the iPhone app on this Mac (bae-ios/test.sh), prints its
// display ID, and keeps it until its input closes: the app moves its window
// onto the display (baeAppTests' MacTestDisplay), so the run never shows on
// the person's displays. The iPhone app's sandbox keeps it from adding a
// display itself.
//
// CoreGraphics adds a virtual display only through its private classes
// `CGVirtualDisplayDescriptor`, `CGVirtualDisplayMode`,
// `CGVirtualDisplaySettings` and `CGVirtualDisplay`, which no SDK header
// declares, so this reaches them through the Objective-C runtime, as the
// shots harness's display does.
//
// Usage: xcrun --sdk macosx swift bae-ios/hosted-tests-display.swift

import CoreGraphics
import Foundation

/// The display's size, in points at one pixel a point: room for the iPhone
/// app's window and its title bar.
let width = 800
let height = 1_000
/// The identity the display shares with the shots harness's display, whose
/// serials it takes from the same set: CoreGraphics makes no display whose
/// identity a display it holds has, so the display takes the first serial
/// that CoreGraphics accepts.
let vendor = 0xB11D
let serials: ClosedRange<UInt32> = 1...8

func fail(_ reason: String) -> Never {
    FileHandle.standardError.write(Data("The hosted tests' display: \(reason)\n".utf8))
    exit(1)
}

func privateClass(_ name: String) -> NSObject.Type {
    guard let found = NSClassFromString(name) as? NSObject.Type else {
        fail("macOS has no class \(name)")
    }
    return found
}

func allocate(_ type: NSObject.Type) -> AnyObject {
    guard let allocated = type.perform(NSSelectorFromString("alloc"))?.takeUnretainedValue()
    else {
        fail("\(type) allocated nothing")
    }
    return allocated
}

/// The instance method `selector` of `type`, as a function of `signature`.
func method<Function>(_ selector: String, of type: NSObject.Type, as signature: Function.Type)
    -> Function
{
    let selector = NSSelectorFromString(selector)
    guard type.instancesRespond(to: selector),
        let implementation = class_getMethodImplementation(type, selector)
    else {
        fail("\(type) has no method \(NSStringFromSelector(selector))")
    }
    return unsafeBitCast(implementation, to: signature)
}

func descriptor(serial: UInt32) -> NSObject {
    let descriptor = privateClass("CGVirtualDisplayDescriptor").init()
    descriptor.setValue(DispatchQueue.main, forKey: "queue")
    descriptor.setValue("bae hosted tests", forKey: "name")
    descriptor.setValue(width, forKey: "maxPixelsWide")
    descriptor.setValue(height, forKey: "maxPixelsHigh")
    // The physical size the descriptor asks for.
    descriptor.setValue(NSValue(size: NSSize(width: 300, height: 375)), forKey: "sizeInMillimeters")
    descriptor.setValue(vendor, forKey: "vendorID")
    descriptor.setValue(vendor, forKey: "productID")
    descriptor.setValue(serial, forKey: "serialNum")
    return descriptor
}

/// `CGVirtualDisplaySettings` that offer the display's one mode.
func settings() -> NSObject {
    let modeClass = privateClass("CGVirtualDisplayMode")
    typealias InitWithSize =
        @convention(c) (AnyObject, Selector, UInt, UInt, Double) -> Unmanaged<NSObject>
    let mode = method("initWithWidth:height:refreshRate:", of: modeClass, as: InitWithSize.self)(
        allocate(modeClass),
        NSSelectorFromString("initWithWidth:height:refreshRate:"),
        UInt(width),
        UInt(height),
        60
    )
    .takeRetainedValue()
    let settings = privateClass("CGVirtualDisplaySettings").init()
    settings.setValue([mode], forKey: "modes")
    return settings
}

/// The display, under the first of `serials` that CoreGraphics takes.
func virtualDisplay() -> NSObject {
    let displayClass = privateClass("CGVirtualDisplay")
    typealias InitWithDescriptor =
        @convention(c) (AnyObject, Selector, AnyObject) -> Unmanaged<NSObject>?
    let initialize = method("initWithDescriptor:", of: displayClass, as: InitWithDescriptor.self)
    typealias ApplySettings = @convention(c) (AnyObject, Selector, AnyObject) -> Bool
    let apply = method("applySettings:", of: displayClass, as: ApplySettings.self)
    for serial in serials {
        guard
            let display = initialize(
                allocate(displayClass),
                NSSelectorFromString("initWithDescriptor:"),
                descriptor(serial: serial)
            )?
            .takeRetainedValue()
        else { continue }
        guard apply(display, NSSelectorFromString("applySettings:"), settings()) else {
            fail("CoreGraphics refused its settings")
        }
        return display
    }
    fail("CoreGraphics refused serials \(serials.lowerBound) to \(serials.upperBound)")
}

let display = virtualDisplay()
guard let id = display.value(forKey: "displayID") as? UInt32, id != 0 else {
    fail("CoreGraphics gave it no display ID")
}
print(id)
fflush(stdout)
// The display lasts until the run closes this program's input, or ends.
Thread.detachNewThread {
    _ = FileHandle.standardInput.readDataToEndOfFile()
    withExtendedLifetime(display) { exit(0) }
}
dispatchMain()
