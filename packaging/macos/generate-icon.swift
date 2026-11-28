// Vector source for the independent GPUI app icon.
// Usage: swift packaging/macos/generate-icon.swift /path/to/Aether.iconset
import AppKit

guard CommandLine.arguments.count == 2 else {
    fatalError("Provide an output .iconset directory")
}
let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: output, withIntermediateDirectories: true)

func color(_ hex: UInt32, alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 255) / 255,
            green: CGFloat((hex >> 8) & 255) / 255,
            blue: CGFloat(hex & 255) / 255, alpha: alpha)
}

func paper(_ coordinates: [(CGFloat, CGFloat)], radius: CGFloat = 8) -> CGPath {
    let points = coordinates.map { CGPoint(x: $0.0, y: $0.1) }
    let path = CGMutablePath()
    for i in points.indices {
        let before = points[(i + points.count - 1) % points.count]
        let point = points[i]
        let after = points[(i + 1) % points.count]
        let d1 = hypot(before.x - point.x, before.y - point.y)
        let d2 = hypot(after.x - point.x, after.y - point.y)
        let r = min(radius, d1 / 3, d2 / 3)
        let start = CGPoint(x: point.x + (before.x - point.x) * r / d1,
                            y: point.y + (before.y - point.y) * r / d1)
        let end = CGPoint(x: point.x + (after.x - point.x) * r / d2,
                          y: point.y + (after.y - point.y) * r / d2)
        if i == 0 { path.move(to: start) } else { path.addLine(to: start) }
        path.addQuadCurve(to: end, control: point)
    }
    path.closeSubpath()
    return path
}

func render(_ size: Int) throws -> Data {
    let context = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8,
                            bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    context.scaleBy(x: CGFloat(size) / 1024, y: CGFloat(size) / 1024)
    context.translateBy(x: 0, y: 1024)
    context.scaleBy(x: 1, y: -1)

    let tile = CGPath(roundedRect: CGRect(x: 80, y: 80, width: 864, height: 864),
                      cornerWidth: 192, cornerHeight: 192, transform: nil)
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: 7), blur: 16,
                      color: color(0x153C35, alpha: 0.16))
    context.setFillColor(color(0x78D7C1))
    context.addPath(tile)
    context.fillPath()
    context.restoreGState()

    // Two folded sheets form the A; the broad lower fold evokes a folder lip.
    let back = paper([(275, 710), (447, 337), (498, 310), (548, 310),
                      (446, 534), (532, 534), (572, 620), (405, 620), (364, 710)])
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: 12), blur: 14,
                      color: color(0x24483F, alpha: 0.20))
    context.setFillColor(color(0x604392))
    context.addPath(back)
    context.fillPath()
    context.restoreGState()

    context.setFillColor(color(0xB8A1DE))
    context.addPath(paper([(446, 534), (532, 534), (572, 620), (486, 620)], radius: 3))
    context.fillPath()

    let front = paper([(548, 310), (748, 710), (616, 710), (480, 426)])
    context.saveGState()
    context.setShadow(offset: CGSize(width: -5, height: 3), blur: 7,
                      color: color(0x36215D, alpha: 0.16))
    context.setFillColor(color(0x8E6CC1))
    context.addPath(front)
    context.fillPath()
    context.restoreGState()

    let image = context.makeImage()!
    let bitmap = NSBitmapImageRep(cgImage: image)
    return bitmap.representation(using: .png, properties: [:])!
}

for base in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let suffix = scale == 2 ? "@2x" : ""
        let name = "icon_\(base)x\(base)\(suffix).png"
        try render(base * scale).write(to: output.appendingPathComponent(name))
    }
}
print("Rendered ten vector icon sizes to \(output.path)")
