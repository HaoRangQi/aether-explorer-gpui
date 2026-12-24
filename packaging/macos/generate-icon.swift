// Aether 应用图标的矢量源：银白文件夹与「也行」勾形。
// Usage: swift packaging/macos/generate-icon.swift /path/to/Aether.iconset
import AppKit

guard CommandLine.arguments.count == 2 else {
    fputs("Usage: swift generate-icon.swift <output.iconset>\n", stderr)
    exit(1)
}
let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)

func color(_ hex: UInt32, alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 255) / 255,
            green: CGFloat((hex >> 8) & 255) / 255,
            blue: CGFloat(hex & 255) / 255, alpha: alpha)
}

func shade(_ context: CGContext, path: CGPath, colors: [UInt32], from: CGPoint, to: CGPoint) {
    context.saveGState()
    context.addPath(path)
    context.clip()
    let gradient = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(),
                              colors: colors.map { color($0) } as CFArray,
                              locations: nil)!
    context.drawLinearGradient(gradient, start: from, end: to, options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    context.restoreGState()
}

func folderBack() -> CGPath {
    let path = CGMutablePath()
    path.move(to: CGPoint(x: 242, y: 580))
    path.addLine(to: CGPoint(x: 242, y: 320))
    path.addQuadCurve(to: CGPoint(x: 286, y: 276), control: CGPoint(x: 242, y: 276))
    path.addLine(to: CGPoint(x: 419, y: 276))
    path.addCurve(to: CGPoint(x: 460, y: 299), control1: CGPoint(x: 440, y: 276), control2: CGPoint(x: 445, y: 283))
    path.addLine(to: CGPoint(x: 484, y: 327))
    path.addQuadCurve(to: CGPoint(x: 512, y: 342), control: CGPoint(x: 495, y: 342))
    path.addLine(to: CGPoint(x: 738, y: 342))
    path.addQuadCurve(to: CGPoint(x: 782, y: 386), control: CGPoint(x: 782, y: 342))
    path.addLine(to: CGPoint(x: 782, y: 580))
    path.closeSubpath()
    return path
}

func folderFront() -> CGPath {
    let path = CGMutablePath()
    path.move(to: CGPoint(x: 250, y: 421))
    path.addLine(to: CGPoint(x: 774, y: 421))
    path.addCurve(to: CGPoint(x: 811, y: 462), control1: CGPoint(x: 801, y: 421), control2: CGPoint(x: 815, y: 438))
    path.addLine(to: CGPoint(x: 771, y: 698))
    path.addQuadCurve(to: CGPoint(x: 721, y: 744), control: CGPoint(x: 765, y: 744))
    path.addLine(to: CGPoint(x: 303, y: 744))
    path.addQuadCurve(to: CGPoint(x: 253, y: 698), control: CGPoint(x: 259, y: 744))
    path.addLine(to: CGPoint(x: 213, y: 462))
    path.addCurve(to: CGPoint(x: 250, y: 421), control1: CGPoint(x: 209, y: 438), control2: CGPoint(x: 223, y: 421))
    path.closeSubpath()
    return path
}

func render(_ size: Int) -> Data {
    let context = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8,
                            bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    context.scaleBy(x: CGFloat(size) / 1024, y: CGFloat(size) / 1024)
    context.translateBy(x: 0, y: 1024)
    context.scaleBy(x: 1, y: -1)

    let tile = CGPath(roundedRect: CGRect(x: 82, y: 82, width: 860, height: 860),
                      cornerWidth: 194, cornerHeight: 194, transform: nil)
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: 12), blur: 22, color: color(0x000000, alpha: 0.22))
    context.addPath(tile)
    context.setFillColor(color(0x1C1C1C))
    context.fillPath()
    context.restoreGState()
    shade(context, path: tile, colors: [0x303030, 0x191919, 0x111111],
          from: CGPoint(x: 512, y: 82), to: CGPoint(x: 512, y: 942))
    context.addPath(tile)
    context.setStrokeColor(color(0xFFFFFF, alpha: 0.16))
    context.setLineWidth(2)
    context.strokePath()

    let back = folderBack()
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: 14), blur: 24, color: color(0x000000, alpha: 0.38))
    context.setFillColor(color(0xB1B1B1))
    context.addPath(back)
    context.fillPath()
    context.restoreGState()
    shade(context, path: back, colors: [0xE5E5E5, 0x989898],
          from: CGPoint(x: 400, y: 276), to: CGPoint(x: 550, y: 664))

    // 纸页与后板留出暗缝，使文件夹在小尺寸下仍有层次。
    let page = CGPath(roundedRect: CGRect(x: 284, y: 373, width: 456, height: 246),
                      cornerWidth: 17, cornerHeight: 17, transform: nil)
    shade(context, path: page, colors: [0xFFFFFF, 0xD8D8D8],
          from: CGPoint(x: 512, y: 373), to: CGPoint(x: 512, y: 619))

    let front = folderFront()
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: 14), blur: 22, color: color(0x000000, alpha: 0.35))
    context.setFillColor(color(0xF1F1F1))
    context.addPath(front)
    context.fillPath()
    context.restoreGState()
    shade(context, path: front, colors: [0xFFFFFF, 0xEBEBEB, 0xCFCFCF],
          from: CGPoint(x: 430, y: 421), to: CGPoint(x: 590, y: 744))
    context.addPath(front)
    context.setStrokeColor(color(0xFFFFFF, alpha: 0.7))
    context.setLineWidth(2)
    context.strokePath()

    // 一枚足够粗的勾形兼作折面；不把品牌缩成难辨认的小字。
    context.move(to: CGPoint(x: 413, y: 571))
    context.addLine(to: CGPoint(x: 486, y: 641))
    context.addLine(to: CGPoint(x: 627, y: 512))
    context.setLineWidth(size <= 32 ? 54 : 47)
    context.setLineCap(.round)
    context.setLineJoin(.round)
    context.setStrokeColor(color(0x2A2A2A))
    context.strokePath()

    return NSBitmapImageRep(cgImage: context.makeImage()!)
        .representation(using: .png, properties: [:])!
}

do {
    try FileManager.default.createDirectory(at: output, withIntermediateDirectories: true)
    for base in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            let suffix = scale == 2 ? "@2x" : ""
            let name = "icon_\(base)x\(base)\(suffix).png"
            try render(base * scale).write(to: output.appendingPathComponent(name))
        }
    }
    print("Rendered ten folder icon sizes to \(output.path)")
} catch {
    fputs("Could not write app icons: \(error.localizedDescription)\n", stderr)
    exit(1)
}
