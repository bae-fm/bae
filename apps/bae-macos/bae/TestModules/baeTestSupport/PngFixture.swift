import AppKit

/// PNG bytes of a solid image for a test that supplies a picture to decode.
enum PngFixture {
    static func bytes(
        width: Int,
        height: Int,
        color: CGColor = CGColor(gray: 0, alpha: 1)
    ) throws -> Data {
        struct NoPng: Error {}
        guard
            let space = CGColorSpace(name: CGColorSpace.sRGB),
            let context = CGContext(
                data: nil,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: width * 4,
                space: space,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        else { throw NoPng() }
        context.setFillColor(color)
        context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        guard let cgImage = context.makeImage(),
            let png = NSBitmapImageRep(cgImage: cgImage)
                .representation(using: .png, properties: [:])
        else { throw NoPng() }
        return png
    }
}
