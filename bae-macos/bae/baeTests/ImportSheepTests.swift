import AppKit
import SwiftUI
import Testing

@testable import bae

@Suite("Import sheep")
@MainActor
struct ImportSheepTests {
    @Test("Every part of the sheep's drawing is in the asset catalog")
    func partsAreInTheCatalog() {
        for art in SheepArt.allCases {
            #expect(NSImage(named: art.assetName) != nil, "\(art.assetName)")
        }
    }

    @Test("Path data reads arcs, relative moves and implicit repeats")
    func pathData() {
        let disc = SheepShapes.disc.boundingRect
        #expect(abs(disc.minX + 50) < 0.01 && abs(disc.maxX - 50) < 0.01)
        #expect(abs(disc.minY + 50) < 0.01 && abs(disc.maxY - 50) < 0.01)

        // A half circle of radius 40 from (-30,-26) to (-8,-38).
        let shine = SheepShapes.shine.currentPoint
        #expect(shine == CGPoint(x: -8, y: -38))

        let lines = Path(svg: "M10 20l5 5 5-5H0V0z")
        #expect(lines.boundingRect == CGRect(x: 0, y: 0, width: 20, height: 25))
    }

    @Test("A turn of the loop is 57 seconds in eight moments")
    func loopLength() {
        #expect(
            SheepSequence.moments.map(\.duration)
                == [7, 7.5, 7, 7, 7.5, 7.5, 6, 7.5]
        )
        #expect(SheepSequence.duration == 57)
        let (moment, time) = SheepSequence.moment(at: 7 + 7.5 + 1 + 57 * 3)
        #expect(moment.duration == 7)
        #expect(abs(time - 1) < 1e-9)
    }

    @Test(
        "A fixed clock holds the sheep at the start of its loop on any Mac",
        arguments: [false, true]
    )
    func fixedClock(reduceMotion: Bool) {
        let motion = ImportSheep.Motion(
            still: false,
            reduceMotion: reduceMotion,
            fixedNow: Date(timeIntervalSinceReferenceDate: 0)
        )
        #expect(motion.isPaused)
        for elapsed in [2.0, 17.0] {
            let frame = motion.painter(elapsed: elapsed)
            #expect(frame.time == 0)
            #expect(
                frame.moment.pose(of: .release(0), at: frame.time).opacity == 0
            )
        }
    }

    @Test(
        "The live sheep follows the Mac's Reduce Motion setting",
        arguments: [false, true]
    )
    func liveMotion(reduceMotion: Bool) {
        let motion = ImportSheep.Motion(
            still: false,
            reduceMotion: reduceMotion,
            fixedNow: nil
        )
        #expect(motion.isPaused == reduceMotion)
        #expect(motion.painter(elapsed: 2).time == (reduceMotion ? 0 : 2))
    }

    @Test("The sheep shows a cover beside it in the still pose")
    func stillWithFixedClock() {
        let motion = ImportSheep.Motion(
            still: true,
            reduceMotion: false,
            fixedNow: Date(timeIntervalSinceReferenceDate: 0)
        )
        #expect(motion.isPaused)
        let frame = motion.painter(elapsed: 2)
        #expect(frame.moment.pose(of: .release(0), at: frame.time).opacity == 1)
    }

    @Test("Every part starts and ends each moment at rest, or unseen")
    func momentsJoin() {
        var parts: [SheepPart] = [
            .roll, .rig, .head, .earLeft, .earRight, .features, .cheekLeft,
            .cheekRight, .mouth, .gape, .munch, .eyes, .heart, .arms,
            .surprise(.left), .surprise(.right), .surprise(.top), .blush,
            .flash, .floatingHeart,
        ]
        parts += (0..<5).map(SheepPart.star)
        parts += (0..<4).map(SheepPart.wind)
        for moment in SheepSequence.moments {
            var all = parts
            for index in moment.releases.indices {
                all += [.release(index), .spin(index)]
            }
            for part in all {
                for time in [0, moment.duration] {
                    let pose = moment.pose(of: part, at: time)
                    // A part drawn only while it moves is unseen at the ends,
                    // wherever it waits.
                    let unseen = part.rest.opacity == 0
                    #expect(
                        unseen ? pose.opacity == 0 : pose.isNear(part.rest),
                        "\(part) at \(time) of a \(moment.duration) s moment: \(pose)"
                    )
                }
            }
        }
    }

    @Test("Moves follow their keys and the easing between them")
    func tracks() {
        let track = SheepTrack(
            [
                SheepKey(0, .rest, .linear),
                SheepKey(1, .at(10, 0, 90, 2), .hold),
                SheepKey(2, .rest.opacity(0), .linear),
            ],
            duration: 3
        )
        #expect(track.pose(at: 0.5) == .at(5, 0, 45, 1.5))
        // A held key stays put until the next one.
        #expect(track.pose(at: 1.9) == .at(10, 0, 90, 2))
        #expect(track.pose(at: 2) == .rest.opacity(0))
        // A track that stops short goes back to its first pose by the end,
        // eased as its last key says.
        #expect(track.pose(at: 2.5).isNear(.rest.opacity(0.5)))
        #expect(track.pose(at: 3) == .rest)
        for ease: SheepEase in [.inOut, .out, .in, .linear, .back, .snap] {
            #expect(abs(ease.progress(0)) < 1e-6)
            #expect(abs(ease.progress(1) - 1) < 1e-6)
        }
    }

    @Test("The sheep draws something, still and mid-moment")
    func draws() throws {
        let size = CGSize(width: 462, height: 383.5)
        let frames: [(SheepMoment, Double)] = [
            (SheepSequence.still, 0),
            (SheepSequence.moments[0], 2.0),
            (SheepSequence.moments[4], 3.2),
        ]
        for (moment, time) in frames {
            let pixels = try #require(
                NSBitmapImageRep(
                    bitmapDataPlanes: nil,
                    pixelsWide: Int(size.width),
                    pixelsHigh: Int(size.height),
                    bitsPerSample: 8,
                    samplesPerPixel: 4,
                    hasAlpha: true,
                    isPlanar: false,
                    colorSpaceName: .deviceRGB,
                    bytesPerRow: 0,
                    bitsPerPixel: 0
                )
            )
            let graphics = try #require(
                NSGraphicsContext(bitmapImageRep: pixels)
            )
            let context = graphics.cgContext
            // The painter's y runs down.
            context.translateBy(x: 0, y: size.height)
            context.scaleBy(x: 1, y: -1)
            NSGraphicsContext.saveGraphicsState()
            NSGraphicsContext.current = graphics
            ImportSheepPainter(moment: moment, time: time)
                .draw(into: context, size: size, accent: .pink)
            NSGraphicsContext.restoreGraphicsState()
            var seen = 0
            for y in stride(from: 0, to: pixels.pixelsHigh, by: 4) {
                for x in stride(from: 0, to: pixels.pixelsWide, by: 4)
                where (pixels.colorAt(x: x, y: y)?.alphaComponent ?? 0) > 0.5 {
                    seen += 1
                }
            }
            #expect(
                seen > 2000,
                "\(moment.duration) s moment at \(time): \(seen)"
            )
        }
    }
}

extension SheepPose {
    fileprivate func isNear(_ other: SheepPose) -> Bool {
        abs(x - other.x) < 1e-6 && abs(y - other.y) < 1e-6
            && abs(
                turn.truncatingRemainder(dividingBy: 360)
                    - other.turn.truncatingRemainder(dividingBy: 360)
            ) < 1e-6
            && abs(scaleX - other.scaleX) < 1e-6
            && abs(scaleY - other.scaleY) < 1e-6
            && abs(opacity - other.opacity) < 1e-6
    }
}
