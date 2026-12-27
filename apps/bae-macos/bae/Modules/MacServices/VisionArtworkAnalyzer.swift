import BaeKit
import CoreImage
import CoreML
import CoreText
import ImageIO
import UniformTypeIdentifiers
import Vision
import os.log

private let logger = Logger.bae("VisionArtworkAnalyzer")

/// Implements the core `ArtworkAnalyzerCallback` with Apple Vision: one
/// `analyze` pass decodes and prepares the image once, then runs barcode
/// detection and text recognition against it in a single synchronous
/// `perform`. Rust calls it from `spawn_blocking`, one call per image and
/// several images at once: each call builds its own requests and handler, and
/// the one `CIContext` they share is safe to use from several threads.
public final class VisionArtworkAnalyzer: ArtworkAnalyzerCallback {
    public init() {}

    /// An image whose long side is under this many pixels is enlarged to it
    /// before Vision reads it. A sweep of one Vision pass per setting over a
    /// real library's 1,639 artwork scans chose this: enlarging to 800 with
    /// Lanczos and sharpening read 148 verified barcodes and catalog numbers
    /// against 145 at the stored size unsharpened — among them a catalog
    /// number on a 636 px back cover that only reads enlarged — while larger
    /// targets (1000–2000) read no more and cost more Vision time per pass.
    static let enlargedLongSide: CGFloat = 800
    /// The unsharp mask every image gets before Vision reads it, enlarged or
    /// not — the same sweep's best setting (radius 1, intensity 0.8); radius
    /// 2 read no more.
    static let unsharpRadius: Double = 1.0
    static let unsharpIntensity: Double = 0.8

    /// How closely Vision reads text. A virtual machine on Apple silicon has
    /// no Neural Engine, and Vision's accurate reading fails there on each
    /// processor that Vision lists, while its fast one reads. An Intel Mac
    /// has no Neural Engine either, and reads accurately on its others.
    private static let textLevel: VNRequestTextRecognitionLevel = {
        #if arch(arm64)
            let hasNeuralEngine = MLComputeDevice.allComputeDevices.contains {
                if case .neuralEngine = $0 {
                    true
                }
                else {
                    false
                }
            }
            return hasNeuralEngine ? .accurate : .fast
        #else
            return .accurate
        #endif
    }()

    /// Renders the prepared image. Core Image converts to the context's
    /// sRGB output, so a grayscale or wide-gamut scan reaches Vision as sRGB
    /// RGBA — as it did in the sweep.
    private let ciContext = CIContext()

    /// An image nothing is printed on reads as empty; one that can't be
    /// decoded, prepared or read throws, so core says the image went unread.
    public func analyze(image: Data) throws -> BridgeArtworkAnalysis {
        guard let decoded = decode(data: image) else {
            logger.error(
                "analyze could not decode an image of \(image.count) bytes"
            )
            throw BridgeArtworkUnreadable.Unreadable(
                detail: "the image couldn't be decoded"
            )
        }
        guard let cgImage = prepared(decoded.image) else {
            logger.error("analyze could not prepare an image for reading")
            throw BridgeArtworkUnreadable.Unreadable(
                detail: "the image couldn't be prepared for reading"
            )
        }

        var barcodes: [String] = []
        let barcodeRequest = VNDetectBarcodesRequest { request, _ in
            let observations =
                (request.results as? [VNBarcodeObservation]) ?? []
            barcodes = Self.detectedBarcodes(observations)
        }
        // CDs/LPs use EAN-13 almost universally; UPC-A is EAN-13 with a
        // leading "0". Keep UPC-E for the rare short form. QR/code128 don't
        // appear on music retail packaging and just add noise.
        barcodeRequest.symbologies = [.ean8, .ean13, .upce]

        var textLines: [String] = []
        let textRequest = VNRecognizeTextRequest { request, _ in
            let observations =
                (request.results as? [VNRecognizedTextObservation]) ?? []
            textLines = Self.importLines(
                observations.compactMap { $0.topCandidates(1).first?.string }
            )
        }
        textRequest.recognitionLevel = Self.textLevel
        textRequest.automaticallyDetectsLanguage = true
        // No language correction: the codes this pass is for — catalog
        // numbers, the digits under a barcode — are not words, and correction
        // rewrites them toward words ("FSR-CD 322" read as "FSA-CO 322"). It
        // is also the configuration the preparation above was measured with.
        // Artist and album text gives up dictionary correction for it.
        textRequest.usesLanguageCorrection = false

        let handler = VNImageRequestHandler(
            cgImage: cgImage,
            orientation: decoded.orientation,
            options: [:]
        )
        do {
            try handler.perform([barcodeRequest, textRequest])
        }
        catch {
            logger.error(
                "analyze perform failed: \(String(reflecting: error))"
            )
            throw BridgeArtworkUnreadable.Unreadable(
                detail:
                    "Vision couldn't read the image: \(error.localizedDescription)"
            )
        }

        return BridgeArtworkAnalysis(barcodes: barcodes, textLines: textLines)
    }

    /// Reads a picture of made-up text that it draws in memory, and keeps
    /// nothing of the result. On an app's first read of text, macOS compiles
    /// Vision's models for the app, which can take more than a minute, and it
    /// keeps them for later runs. Blocks until the read ends.
    public func prepareTextReading(
        reportingTo bugReporter: BugReports
    ) {
        guard let picture = Self.madeUpTextPicture() else {
            logger.reportBug(
                operation: "prepare text reading",
                detail: "the made-up picture couldn't be drawn",
                to: bugReporter
            )
            return
        }
        do {
            _ = try analyze(image: picture)
        }
        catch {
            // `analyze` logged the cause. An import reads its own pictures,
            // so this failure changes nothing for the person.
        }
    }

    /// A PNG of black lines of text on white. A read of a picture without
    /// text compiles only part of the models.
    private static func madeUpTextPicture() -> Data? {
        let width = Int(enlargedLongSide)
        let height = width / 2
        guard
            let context = CGContext(
                data: nil,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: 0,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        else {
            return nil
        }
        context.setFillColor(CGColor(gray: 1, alpha: 1))
        context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        let font = CTFontCreateWithName("Helvetica" as CFString, 48, nil)
        let lines = ["Made-up cover text", "LBL-1001", "0 123456 789012"]
        for (index, text) in lines.enumerated() {
            let line = CTLineCreateWithAttributedString(
                NSAttributedString(
                    string: text,
                    attributes: [
                        NSAttributedString.Key(kCTFontAttributeName as String):
                            font
                    ]
                )
            )
            context.textPosition = CGPoint(x: 60, y: 300 - 100 * index)
            CTLineDraw(line, context)
        }
        let data = NSMutableData()
        guard let image = context.makeImage(),
            let destination = CGImageDestinationCreateWithData(
                data,
                UTType.png.identifier as CFString,
                1,
                nil
            )
        else {
            return nil
        }
        CGImageDestinationAddImage(destination, image, nil)
        guard CGImageDestinationFinalize(destination) else { return nil }
        return data as Data
    }

    /// The lines of 3 to 80 characters, without the spaces at their ends, in
    /// the order read.
    static func importLines(_ read: [String]) -> [String] {
        read.compactMap { line in
            let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
            guard trimmed.count >= 3, trimmed.count <= 80 else { return nil }
            return trimmed
        }
    }

    /// Each payload once, sorted, so two passes over one image read the same.
    private static func detectedBarcodes(
        _ observations: [VNBarcodeObservation]
    ) -> [String] {
        Set(observations.compactMap(\.payloadStringValue)).sorted()
    }

    /// The image file's bytes as ImageIO decodes them, with the orientation
    /// its EXIF names so Vision reads it upright.
    func decode(
        data: Data
    ) -> (image: CGImage, orientation: CGImagePropertyOrientation)? {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
            let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
        else {
            return nil
        }
        let properties =
            CGImageSourceCopyPropertiesAtIndex(source, 0, nil)
            as? [CFString: Any]
        let orientation =
            (properties?[kCGImagePropertyOrientation] as? UInt32)
            .flatMap(CGImagePropertyOrientation.init(rawValue:)) ?? .up
        return (image, orientation)
    }

    /// The image Vision reads: enlarged with Lanczos when its long side is
    /// under `enlargedLongSide`, then unsharp-masked. Rendered after each
    /// step, as the sweep that chose these settings did, so what Vision sees
    /// is what was measured. Nothing is written to disk.
    func prepared(_ image: CGImage) -> CGImage? {
        let longSide = CGFloat(max(image.width, image.height))
        var working = image
        if longSide < Self.enlargedLongSide {
            let enlarged = CIImage(cgImage: image)
                .applyingFilter(
                    "CILanczosScaleTransform",
                    parameters: [
                        kCIInputScaleKey: Self.enlargedLongSide / longSide,
                        kCIInputAspectRatioKey: 1.0,
                    ]
                )
            guard let rendered = render(enlarged, in: enlarged.extent.integral)
            else {
                return nil
            }
            working = rendered
        }
        let input = CIImage(cgImage: working)
        let sharpened = input.applyingFilter(
            "CIUnsharpMask",
            parameters: [
                kCIInputRadiusKey: Self.unsharpRadius,
                kCIInputIntensityKey: Self.unsharpIntensity,
            ]
        )
        return render(sharpened, in: input.extent)
    }

    private func render(_ image: CIImage, in extent: CGRect) -> CGImage? {
        ciContext.createCGImage(image.cropped(to: extent), from: extent)
    }
}
