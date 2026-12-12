// Draws the background of the .dmg window: an arrow from happyTelex to
// Applications, and what to do when macOS blocks the first opening.
//
// Usage: swift render_background.swift <out.png> <scale>
//
// The size and the two icon centres must match tools/dmg/build_layout.sh.
// White, with the logo kit's blue and navy (D66). The icons are 80 wide and bring
// their own names, which Finder writes below them: keep that area empty.

import AppKit

let args = CommandLine.arguments
guard args.count == 3, let scale = Int(args[2]), scale > 0 else {
    FileHandle.standardError.write("usage: render_background.swift <out.png> <scale>\n".data(using: .utf8)!)
    exit(1)
}
let width = 600, height = 400
let appX = 180.0, applicationsX = 420.0, iconY = 150.0  // measured from the top

func rgb(_ hex: Int) -> NSColor {
    NSColor(deviceRed: Double(hex >> 16 & 0xFF) / 255, green: Double(hex >> 8 & 0xFF) / 255,
            blue: Double(hex & 0xFF) / 255, alpha: 1)
}
let navy = rgb(0x0B1F3A), blue = rgb(0x1A8FE3), grey = rgb(0x4A5A6E), line = rgb(0xE1E8EF)

let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: width * scale, pixelsHigh: height * scale,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
rep.size = NSSize(width: width, height: height)
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

NSColor.white.setFill()
NSRect(x: 0, y: 0, width: width, height: height).fill()

func write(_ text: String, x: Double = 0, top: Double, size: Double, weight: NSFont.Weight,
           color: NSColor, centred: Bool = false) {
    let font = NSFont.systemFont(ofSize: size, weight: weight)
    let string = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: color])
    let used = string.size()
    let left = centred ? (Double(width) - Double(used.width)) / 2 : x
    string.draw(at: NSPoint(x: left,
                            y: Double(height) - top - Double(used.height)))
}

write("Kéo happyTelex vào Applications", top: 34, size: 22, weight: .semibold, color: navy, centred: true)

blue.setStroke()
let y = Double(height) - iconY
let arrow = NSBezierPath()
arrow.lineWidth = 3
arrow.lineCapStyle = .round
arrow.lineJoinStyle = .round
let middle = (appX + applicationsX) / 2
arrow.move(to: NSPoint(x: middle - 30, y: y))
arrow.line(to: NSPoint(x: middle + 30, y: y))
arrow.move(to: NSPoint(x: middle + 18, y: y + 12))
arrow.line(to: NSPoint(x: middle + 30, y: y))
arrow.line(to: NSPoint(x: middle + 18, y: y - 12))
arrow.stroke()

line.setFill()
NSRect(x: 60, y: height - 252, width: width - 120, height: 1).fill()

write("Lần đầu mở, macOS sẽ chặn. Cách mở:", x: 60, top: 270, size: 13, weight: .semibold, color: navy)
let steps = [
    "Mở happyTelex từ thư mục Applications, bấm Xong (Done).",
    "Vào Cài đặt Hệ thống › Quyền riêng tư & Bảo mật.",
    "Kéo xuống, bấm Vẫn mở (Open Anyway).",
]
for (index, step) in steps.enumerated() {
    let top = 296 + Double(index) * 24
    write("\(index + 1)", x: 60, top: top, size: 13, weight: .semibold, color: rgb(0x1477C9))
    write(step, x: 80, top: top, size: 13, weight: .regular, color: grey)
}

NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[1]))
