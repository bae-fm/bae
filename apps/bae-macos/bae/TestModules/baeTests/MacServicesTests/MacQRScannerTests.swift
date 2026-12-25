import CoreImage.CIFilterBuiltins
import CoreVideo
import Testing

@testable import MacServices

@Suite("QR scanner frame decoding")
struct MacQRScannerTests {
    @Test("a camera pixel buffer containing a QR code yields its payload")
    func decodesQRCodeFromPixelBuffer() throws {
        let payload = "restore-code-payload"
        let pixelBuffer = try Self.pixelBuffer(of: Self.qrCode(payload))

        #expect(try VisionQRCodeDecoder.payload(in: pixelBuffer) == payload)
    }

    @Test("a QR code turned in the picture yields its payload")
    func aTurnedCodeReads() throws {
        let payload = "restore-code-payload"
        let turned = try Self.qrCode(payload).oriented(.right)
        let pixelBuffer = try Self.pixelBuffer(of: turned)

        #expect(try VisionQRCodeDecoder.payload(in: pixelBuffer) == payload)
    }

    private static func qrCode(_ payload: String) throws -> CIImage {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(payload.utf8)
        return try #require(filter.outputImage)
            .transformed(
                by: CGAffineTransform(scaleX: 12, y: 12)
            )
    }

    /// `image` as a camera's frame carries it.
    private static func pixelBuffer(of image: CIImage) throws -> CVPixelBuffer {
        var storage: CVPixelBuffer?
        let status = CVPixelBufferCreate(
            kCFAllocatorDefault,
            Int(image.extent.width),
            Int(image.extent.height),
            kCVPixelFormatType_32BGRA,
            [kCVPixelBufferIOSurfacePropertiesKey: [:]] as CFDictionary,
            &storage
        )
        #expect(status == kCVReturnSuccess)
        let pixelBuffer = try #require(storage)
        CIContext()
            .render(
                image,
                to: pixelBuffer,
                bounds: image.extent,
                colorSpace: CGColorSpaceCreateDeviceRGB()
            )
        return pixelBuffer
    }
}
