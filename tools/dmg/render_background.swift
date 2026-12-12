// Draws the background of the .dmg window: an arrow from happyTelex to
// Applications, and what to do when macOS blocks the first opening.
//
// Usage: swift render_background.swift <out.png> <scale>
//
// The size and the two icon centres must match tools/dmg/build_layout.sh.
// One mid-tone blue everywhere: Finder may write the icon names in black or in
// white (dark mode), and both are readable on it (at least 4.4 to 1).

import AppKit

let args = CommandLine.arguments
guard args.count == 3, let scale = Int(args[2]), scale > 0 else {
    FileHandle.standardError.write("usage: render_background.swift <out.png> <scale>\n".data(using: .utf8)!)
    exit(1)
}
let width = 600, height = 400
let appX = 150.0, applicationsX = 450.0, iconY = 190.0  // measured from the top

let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: width * scale, pixelsHigh: height * scale,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
rep.size = NSSize(width: width, height: height)
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

NSColor(deviceRed: 0x3D / 255, green: 0x78 / 255, blue: 0xC4 / 255, alpha: 1).setFill()
NSRect(x: 0, y: 0, width: width, height: height).fill()

// A white edge around the app icon, which is blue too. 112 is the icon size in
// build_layout.sh, 22% its corner radius.
let edge = 4.0, icon = 112.0
NSColor.white.setFill()
NSBezierPath(
    roundedRect: NSRect(x: appX - icon / 2 - edge, y: Double(height) - iconY - icon / 2 - edge,
                        width: icon + 2 * edge, height: icon + 2 * edge),
    xRadius: icon * 0.22 + edge, yRadius: icon * 0.22 + edge).fill()

func write(_ text: String, top: Double, size: Double, weight: NSFont.Weight) {
    let style = NSMutableParagraphStyle()
    style.alignment = .center
    style.lineSpacing = 3
    let attributes: [NSAttributedString.Key: Any] = [
        .font: NSFont.systemFont(ofSize: size, weight: weight),
        .foregroundColor: NSColor.white, .paragraphStyle: style,
    ]
    let box = NSSize(width: Double(width) - 60, height: 200)
    let options: NSString.DrawingOptions = [.usesLineFragmentOrigin, .usesFontLeading]
    let used = (text as NSString).boundingRect(with: box, options: options, attributes: attributes)
    (text as NSString).draw(
        with: NSRect(x: 30, y: Double(height) - top - used.height, width: box.width, height: used.height),
        options: options, attributes: attributes)
}

write("Kéo happyTelex vào Applications", top: 36, size: 24, weight: .semibold)
write("""
    Sau đó mở happyTelex từ thư mục Applications.
    Lần đầu macOS sẽ chặn: bấm Xong (Done), rồi vào Cài đặt Hệ thống ›
    Quyền riêng tư & Bảo mật, kéo xuống và bấm Vẫn mở (Open Anyway).
    """, top: 312, size: 13, weight: .medium)

NSColor.white.setStroke()
let y = Double(height) - iconY
let arrow = NSBezierPath()
arrow.lineWidth = 6
arrow.lineCapStyle = .round
arrow.lineJoinStyle = .round
let middle = (appX + applicationsX) / 2
arrow.move(to: NSPoint(x: middle - 42, y: y))
arrow.line(to: NSPoint(x: middle + 42, y: y))
arrow.move(to: NSPoint(x: middle + 22, y: y + 20))
arrow.line(to: NSPoint(x: middle + 42, y: y))
arrow.line(to: NSPoint(x: middle + 22, y: y - 20))
arrow.stroke()

NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[1]))
