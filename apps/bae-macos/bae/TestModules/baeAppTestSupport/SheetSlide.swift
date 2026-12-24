import Foundation

/// The slide with which AppKit opens and closes a sheet, an alert among them.
///
/// AppKit slides each sheet for about 0.27 s as it opens and again as it
/// closes, and holds the main thread meanwhile.
enum SheetSlide {
    /// Makes the app's sheets open and close at once. The test bundles'
    /// principal classes call it before the first test.
    ///
    /// `NSSheetAnimationTime` is an undocumented default that gives the slide's
    /// length in seconds, which AppKit reads at the first sheet of the launch.
    /// No documented setting of the app turns the slide off: AppKit reads
    /// neither a sheet's `animationBehavior` nor `NSWindowResizeTime` for it,
    /// and Reduce motion is a setting of the whole Mac. `SheetSlideTests` fails
    /// when AppKit stops reading the default.
    static func turnOff() {
        UserDefaults.standard.register(defaults: ["NSSheetAnimationTime": 0])
    }
}
