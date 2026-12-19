import QuartzCore

/// Marks a Core Animation animation that keeps no app from settling, for the
/// hosted tests of debug builds, which wait for the app to settle before they
/// read what an interaction did. The render server plays such an animation,
/// its end does no work, and the app shows nothing different when it ends.
public enum UnwaitedMotion {
    /// Marks `animation` as one the settled signal leaves out. An optimized
    /// build marks nothing.
    public static func mark(_ animation: CAAnimation) {
        #if DEBUG
            animation.setValue(true, forKey: key)
        #endif
    }

    #if DEBUG
        private static let key = "bae.unwaitedMotion"

        /// Whether `mark` marked `animation`.
        public static func isMarked(_ animation: CAAnimation) -> Bool {
            animation.value(forKey: key) != nil
        }
    #endif
}
