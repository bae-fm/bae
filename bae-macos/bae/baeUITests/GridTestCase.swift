import XCTest

/// The base of the grid's UI test classes: the first launch of a freshly
/// built app takes the system seconds longer than any later one (it checks the
/// new binary before the app's own code runs), which would count against the
/// first test of the run. Each class's set-up launches and ends the app once
/// before its first test, the first class of the run only, and prints how
/// long that took, so a slow warm-up still shows.
class GridTestCase: XCTestCase {
    override class func setUp() {
        super.setUp()
        MainActor.assumeIsolated { AppWarmUp.run() }
    }
}

@MainActor
private enum AppWarmUp {
    private static var done = false

    static func run() {
        guard !done else { return }
        done = true
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try? FileManager.default.createDirectory(
            at: home,
            withIntermediateDirectories: true
        )
        defer { try? FileManager.default.removeItem(at: home) }
        let app = XCUIApplication()
        app.launchEnvironment["HOME"] = home.path
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        let began = CACurrentMediaTime()
        app.launch()
        print(
            "WARMUP the first launch took \(Int((CACurrentMediaTime() - began) * 1000)) ms"
        )
        XCTestCase.end(app)
    }
}
