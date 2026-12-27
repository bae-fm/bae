import SwiftUI

extension View {
    /// The view with Reduce Motion on or off, or as the Mac has it for nil.
    ///
    /// SwiftUI's `accessibilityReduceMotion` is read-only, and the system's
    /// setting is for the whole Mac, so this writes the undocumented key
    /// `_accessibilityReduceMotion` behind it, for this view alone. When
    /// SwiftUI drops the key this stops compiling, and when the key stops
    /// setting the value the reduced-motion tests of `LogoMotionTests`,
    /// `ImageTileLoadingTests`, `LibraryReducedMotionTests` and
    /// `LibrarySidePaneSpringTests` fail.
    func reducingMotion(_ reduces: Bool?) -> some View {
        transformEnvironment(\._accessibilityReduceMotion) {
            $0 = reduces ?? $0
        }
    }
}
