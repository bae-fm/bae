import BaeKit
import SwiftUI

#if DEBUG
    /// The recorder of a window's motion, which a grid test makes for the
    /// window it opens (`MotionRecorder`).
    typealias MotionRecorderHandle = MotionRecorder
#else
    /// A release build has no recorder: a handle is always nil.
    enum MotionRecorderHandle {}
#endif

extension EnvironmentValues {
    /// The recorder of the window's motion, nil in a window the person uses.
    @Entry
    var motionRecorder: MotionRecorderHandle?
}

extension View {
    /// Gives these views `recorder`, which records their window's motion and,
    /// in a debug build, counts their SwiftUI work (`viewWorkCounter`).
    func motionRecorder(_ recorder: MotionRecorderHandle?) -> some View {
        #if DEBUG
            environment(\.motionRecorder, recorder)
                .environment(\.viewWorkCounter, recorder?.viewWork)
        #else
            environment(\.motionRecorder, recorder)
        #endif
    }
}
