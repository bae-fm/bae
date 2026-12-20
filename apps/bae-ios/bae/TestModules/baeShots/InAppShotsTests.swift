import MenuActivation
import Testing
import UIKit
import XCTest

@testable import IosComponents
@testable import ShotsRunner

/// Takes bae's iOS shots from inside the shots host app, which runs in this
/// test's process: for each scene the run asks for, it waits for the host's
/// mark that the scene has settled, makes the touches the scene names, captures
/// the screen, and writes `<board>@ios.png` and the element list
/// `<board>@ios.json` that the harness's `ShotElementList` reads from the
/// accessibility tree. `builds shots take` runs it through the
/// `//apps/bae-ios/bae:baeShots` target, and the run's `report.txt` has each
/// scene's time and display capture count.
@MainActor
final class InAppShotsTests: XCTestCase {
    private var report: [String] = []
    private let keyboard = InAppKeyboard()

    private struct Failed: Error, CustomStringConvertible {
        let description: String
    }

    func testTakeShots() async throws {
        let clock = ContinuousClock()
        let started = clock.now
        try InAppScreen.requireAccessibility()
        let environment = ProcessInfo.processInfo.environment
        let request = try ShotRequest(environment)
        try request.part?.claim()
        let out = request.out
        try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
        // A scene that crashes the host ends this process, and xcodebuild runs
        // the test again: the file names the scene, so the second run fails
        // at once instead of taking the scenes again.
        let progress = out.appendingPathComponent(ShotRunner.progressFile)
        if FileManager.default.fileExists(atPath: progress.path) {
            let scene = try String(contentsOf: progress, encoding: .utf8)
            throw ShotError.restarted(scene.isEmpty ? nil : scene)
        }
        try Data().write(to: progress)
        keyboard.watch()
        let scene = try XCTUnwrap(
            UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
        )
        let listing = try await mark(ShotLaunch.listed, ShotLaunch.listingFailed, on: scene)
        let listed = try XCTUnwrap(listing.accessibilityLabel, "the host's listing has no label")
        let ids = listed.split(separator: "\n").map(String.init)
        note("listed \(ids.count) scenes after \(clock.now - started)")
        ShotRunner.next()
        var failures: [String] = []
        for id in ids {
            let began = clock.now
            do {
                try Data(id.utf8).write(to: progress)
                let captures = try await shoot(id, on: scene, into: out)
                note("\(id): \(milliseconds(clock.now - began)) ms, \(captures) display captures")
            }
            catch {
                failures.append("\(id): \(error)")
                note("\(id): FAILED after \(milliseconds(clock.now - began)) ms: \(error)")
            }
            ShotRunner.next()
        }
        note("all \(ids.count) scenes after \(clock.now - started)")
        try Data(report.joined(separator: "\n").utf8)
            .write(to: out.appendingPathComponent("report.txt"))
        try FileManager.default.removeItem(at: progress)
        guard failures.isEmpty else { throw ShotRunner.Failed(failures: failures) }
    }

    private func milliseconds(_ duration: Duration) -> Int {
        let parts = duration.components
        return Int(parts.seconds) * 1000 + Int(parts.attoseconds / 1_000_000_000_000_000)
    }

    private func note(_ line: String) {
        report.append(line)
    }

    private func shoot(_ id: String, on scene: UIWindowScene, into out: URL) async throws -> Int {
        var mark = try await mark(ShotLaunch.ready(id), ShotLaunch.failed(id), on: scene)
        var number = 0
        while let value = mark.accessibilityValue, !value.isEmpty {
            number += 1
            let touch = try ShotTouch(markValue: value)
            switch touch.gesture {
            case .tap: try tap(touch.label, scene: id, mark: mark, on: scene)
            case .hold: try hold(touch.label, scene: id, mark: mark, on: scene)
            }
            mark = try await self.mark(
                ShotLaunch.opened(id, after: number),
                ShotLaunch.failed(id),
                on: scene
            )
        }
        let window = try screenWindow(on: scene)
        if focusedField(in: window) != nil {
            // The keyboard shows, and what makes room for it moves until the
            // focused field is above it.
            try await wait(for: "the focused field above the keyboard") {
                window.layoutIfNeeded()
                guard keyboard.isUp, let field = focusedField(in: window) else { return false }
                return field.convert(field.bounds, to: nil).maxY <= keyboard.frame.minY
            }
        }
        // A view's layout can be where it ends while the screen still shows
        // it moving there.
        let clock = ContinuousClock()
        let end = clock.now.advanced(by: .seconds(HangGuard.seconds))
        while isMoving(window.layer) {
            guard clock.now < end else { throw Failed(description: "still animating") }
            await InAppScreen.displayed(frames: 1)
        }
        let frame = mark.convert(mark.bounds, to: nil)
        let display = scene.screen
        let url = ShotRequest.picture(of: id, in: out)
        let captures: Int
        if frame.height > display.bounds.height {
            // The host writes the whole window before sending its final mark.
            guard FileManager.default.fileExists(atPath: url.path) else {
                throw ShotError.noHostPicture(id)
            }
            captures = 0
        }
        else {
            let picture = try await InAppScreen.settledPicture(
                of: frame,
                on: display,
                clock: clock,
                before: end
            )
            guard let png = picture.image.pngData() else { throw ShotError.pngEncodingFailed(id) }
            try png.write(to: url)
            captures = picture.captures
        }
        let elements = try ShotElementList.read(
            board: id,
            host: try InAppTree.app(of: window),
            frame: frame,
            marked: try ShotLaunch.frames(from: mark.accessibilityLabel ?? ""),
            scale: Int(display.scale)
        )
        try elements.json()
            .write(to: url.deletingPathExtension().appendingPathExtension("json"))
        return captures
    }

    /// Activates the element of the scene's element list that `named` names
    /// (`element(named:scene:mark:on:)`), as VoiceOver's double tap does, or,
    /// for a menu's row, which takes none, runs what a tap on the row runs.
    private func tap(_ named: String, scene id: String, mark: UIView, on scene: UIWindowScene)
        throws
    {
        let touched = try element(named: named, scene: id, mark: mark, on: scene)
        let (label, object) = (touched.label, touched.object)
        let window = try screenWindow(on: scene)
        guard isMenuRow(object) else {
            guard object.accessibilityActivate() else {
                throw Failed(description: "“\(label)” took no activation")
            }
            return
        }
        switch MenuActivation.activate(titled: label, in: menus(below: window)) {
        case .activated:
            return
        case .missingRow:
            throw Failed(description: "no menu row titled “\(label)”")
        case .unsupportedRow:
            throw Failed(description: "“\(label)” took no activation")
        }
    }

    /// Opens the menu of the row of the scene's element list that `named`
    /// names (`element(named:scene:mark:on:)`), as a long press on it that
    /// holds does (`IosRowLongPress`).
    private func hold(_ named: String, scene id: String, mark: UIView, on scene: UIWindowScene)
        throws
    {
        let touched = try element(named: named, scene: id, mark: mark, on: scene)
        let (label, frame) = (touched.label, touched.frame)
        let middle = CGPoint(x: frame.midX, y: frame.midY)
        let window = try screenWindow(on: scene)
        guard
            let press = views(below: window).compactMap({ $0 as? IosRowLongPress.RowView })
                .last(where: { $0.convert($0.bounds, to: nil).contains(middle) })
        else {
            throw Failed(description: "“\(label)” has no long press")
        }
        press.open()
    }

    /// The element of the scene's element list that `named` names, with the
    /// label it names and its frame on the screen. `named` is the element's
    /// label, and a label that several elements have ends in `#` and the
    /// number of the one meant, counted from 1 in reading order.
    private func element(named: String, scene id: String, mark: UIView, on scene: UIWindowScene)
        throws -> Touched
    {
        let parts = named.split(separator: "#", omittingEmptySubsequences: false)
        let number = parts.count > 1 ? parts.last.flatMap { Int($0) } : nil
        let label = number == nil ? named : parts.dropLast().joined(separator: "#")
        let window = try screenWindow(on: scene)
        let frame = mark.convert(mark.bounds, to: nil)
        let tree = try InAppTree.app(of: window)
        let listed =
            try ShotElementList.elements(
                board: id,
                host: tree,
                frame: frame,
                reached: try ShotLaunch.frames(from: mark.accessibilityLabel ?? "").reached
            )
            .filter { $0.label == label }
        let index = (number ?? 1) - 1
        guard listed.indices.contains(index), number != nil || listed.count == 1 else {
            throw Failed(description: "\(listed.count) elements labelled “\(label)”")
        }
        let bounds = listed[index].bounds
        let target = nodes(below: tree)
            .first {
                $0.label == label && abs($0.frame.minX - frame.minX - bounds.x) < 0.5
                    && abs($0.frame.minY - frame.minY - bounds.y) < 0.5
                    && $0.object?.isAccessibilityElement == true
            }
        guard let target, let object = target.object else {
            throw Failed(description: "no object labelled “\(label)”")
        }
        return Touched(label: label, object: object, frame: target.frame)
    }

    /// Whether a layer below `layer`, itself included, runs an animation
    /// that ends.
    private func isMoving(_ layer: CALayer) -> Bool {
        let ends = (layer.animationKeys() ?? [])
            .contains { key in
                guard let animation = layer.animation(forKey: key) else { return false }
                return animation.repeatCount == 0 && animation.repeatDuration == 0
                    && animation.duration < 10
            }
        return ends || (layer.sublayers ?? []).contains(where: isMoving)
    }

    private func focusedField(in view: UIView) -> UIView? {
        if view.isFirstResponder && view is any UITextInput { return view }
        return view.subviews.lazy.compactMap { self.focusedField(in: $0) }.first
    }

    private func shownWindow(on scene: UIWindowScene) -> UIWindow? {
        scene.windows.first {
            $0.accessibilityIdentifier == ShotLaunch.screen && !$0.isHidden
        }
    }

    private func screenWindow(on scene: UIWindowScene) throws -> UIWindow {
        try XCTUnwrap(shownWindow(on: scene))
    }

    /// The host's mark `identifier`, once it shows; throws what the host says
    /// when it shows `failed` instead.
    private func mark(_ identifier: String, _ failed: String, on scene: UIWindowScene)
        async throws -> UIView
    {
        var found: UIView?
        try await wait(for: identifier) {
            // A UI test's wait for the mark reads the whole tree, which makes
            // a lazy stack build its rows below the screen, and some scenes
            // wait for what those rows read.
            if let window = shownWindow(on: scene) {
                _ = try InAppTree.app(of: window)
            }
            found = scene.windows
                .filter { $0.windowLevel == .alert + 1 && !$0.isHidden }
                .compactMap { $0.rootViewController?.view.subviews.first }
                .first { [identifier, failed].contains($0.accessibilityIdentifier) }
            return found != nil
        }
        let mark = try XCTUnwrap(found)
        guard mark.accessibilityIdentifier == identifier else {
            throw Failed(description: mark.accessibilityLabel ?? "the host failed")
        }
        return mark
    }

    /// Returns once `condition` holds, read at each idle of the main run
    /// loop, and fails after the harness's hang guard.
    private func wait(for what: String, _ condition: () throws -> Bool) async throws {
        let clock = ContinuousClock()
        let end = clock.now.advanced(by: .seconds(HangGuard.seconds))
        while try !condition() {
            guard clock.now < end else { throw Failed(description: "waited for \(what)") }
            await idle()
        }
    }

    private func idle() async {
        await withCheckedContinuation { continuation in
            let observer = CFRunLoopObserverCreateWithHandler(
                nil,
                CFRunLoopActivity.beforeWaiting.rawValue,
                false,
                CFIndex.max
            ) { _, _ in continuation.resume() }
            CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
        }
    }
}

/// How the shots test finds a shown menu's rows.
extension InAppShotsTests {
    /// Whether `object` is drawn by a system menu's list, which UIKit gives no
    /// public class: the object or a view or container above it is one.
    private func isMenuRow(_ object: NSObject) -> Bool {
        var next: NSObject? = object
        while let current = next {
            if String(describing: type(of: current)) == "_UIContextMenuListView" { return true }
            next =
                (current as? UIView)?.superview ?? (current as? UIAccessibilityElement)?
                .accessibilityContainer as? NSObject
        }
        return false
    }

    private func nodes(below node: InAppNode) -> [InAppNode] {
        [node] + node.children.compactMap { $0 as? InAppNode }.flatMap(nodes(below:))
    }

    private func views(below view: UIView) -> [UIView] {
        [view] + view.subviews.flatMap(views(below:))
    }

    private func menus(below view: UIView) -> [UIContextMenuInteraction] {
        view.interactions.compactMap { $0 as? UIContextMenuInteraction }
            + view.subviews.flatMap(menus(below:))
    }
}

/// The element a scene's touch names: the label the touch names, the object
/// that stands for the element, and its frame on the screen.
private struct Touched {
    let label: String
    let object: NSObject
    let frame: CGRect
}

/// Whether the system keyboard is up, from its notifications.
@MainActor
private final class InAppKeyboard {
    private(set) var isUp = false
    /// Where the keyboard is on the screen.
    private(set) var frame = CGRect.null
    private var observers: [any NSObjectProtocol] = []

    func watch() {
        let changes = [
            (UIResponder.keyboardDidShowNotification, true),
            (UIResponder.keyboardWillHideNotification, false),
        ]
        observers = changes.map { name, up in
            NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) {
                [weak self] note in
                let key = UIResponder.keyboardFrameEndUserInfoKey
                let frame = (note.userInfo?[key] as? NSValue)?.cgRectValue
                MainActor.assumeIsolated {
                    self?.isUp = up
                    if let frame { self?.frame = frame }
                }
            }
        }
    }
}

@MainActor
struct InAppScreenTests {
    @Test(
        arguments: [
            (CGBitmapInfo(alpha: .noneSkipFirst, byteOrder: .order32Little), 3),
            (CGBitmapInfo(alpha: .noneSkipFirst, byteOrder: .order32Big), 0),
            (CGBitmapInfo(alpha: .noneSkipLast, byteOrder: .order32Little), 0),
            (CGBitmapInfo(alpha: .noneSkipLast, byteOrder: .order32Big), 3),
        ],
        0..<4
    )
    func screenColorChanges(
        layout: (CGBitmapInfo, Int),
        byte: Int
    ) throws {
        let (format, padding) = layout
        let frame = CGRect(x: 0, y: 0, width: 1, height: 1)
        func pixel(_ data: Data) throws -> InAppScreen.Sample {
            let provider = try #require(CGDataProvider(data: data as CFData))
            let image = try #require(
                CGImage(
                    width: 1,
                    height: 1,
                    bitsPerComponent: 8,
                    bitsPerPixel: 32,
                    bytesPerRow: 4,
                    space: CGColorSpaceCreateDeviceRGB(),
                    bitmapInfo: format,
                    provider: provider,
                    decode: nil,
                    shouldInterpolate: false,
                    intent: .defaultIntent
                )
            )
            return try InAppScreen.Sample(frame, in: UIImage(cgImage: image), scale: 1)
        }
        var bytes = Data([32, 63, 127, 251])
        let original = try pixel(bytes)
        bytes[byte] += 1
        let changed = try pixel(bytes)
        #expect(changed.matches(original) == (byte == padding))
    }
}
