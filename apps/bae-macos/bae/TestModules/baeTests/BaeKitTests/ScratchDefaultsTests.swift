import Foundation
import ScratchDefaults
import Testing

@MainActor
struct ScratchDefaultsTests {
    @Test("scratch preferences are removed once their last user releases them")
    func removedOnRelease() {
        var released = ""
        autoreleasepool {
            let defaults = ScratchDefaults()
            defaults.set(true, forKey: "saved")
            released = defaults.suite
            #expect(Self.saved(in: released) != nil)
        }

        #expect(Self.saved(in: released) == nil)
    }

    private static func saved(in suite: String) -> Any? {
        UserDefaults.standard.persistentDomain(forName: suite)?["saved"]
    }
}
