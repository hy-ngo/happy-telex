// Renders an SVG to PNG (exact pixel sizes) or PDF with AppKit. macOS only.
//
// Usage:
//   swift render_svg.swift png <input.svg> <keep|black|white> <out.png>:<px> [<out.png>:<px> ...]
//   swift render_svg.swift pdf <input.svg> <out.pdf> <points>
//
// Note: the PDF is drawn from the SVG as given, so pass the black SVG for a template.
//
// PNG mode: each size is drawn from the SVG itself (never resampled from another
// bitmap). With black or white, every pixel's RGB is forced to that colour and only
// alpha is kept, which is what a macOS template image needs.

import AppKit

func die(_ message: String) -> Never {
    FileHandle.standardError.write((message + "\n").data(using: .utf8)!)
    exit(1)
}

let args = CommandLine.arguments
guard args.count >= 5 else {
    die("usage: render_svg.swift png <svg> <keep|black|white> <out.png>:<px> ... | pdf <svg> <out.pdf> <points>")
}
let mode = args[1]
let svgPath = args[2]
guard let image = NSImage(contentsOfFile: svgPath) else { die("cannot load \(svgPath)") }

if mode == "png" {
    let paint = args[3]
    guard ["keep", "black", "white"].contains(paint) else { die("paint must be keep, black or white") }

    for spec in args[4...] {
        guard let colon = spec.lastIndex(of: ":"),
              let px = Int(spec[spec.index(after: colon)...]), px > 0 else {
            die("bad output spec \(spec), expected <out.png>:<px>")
        }
        let outPath = String(spec[..<colon])

        let rep = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
            colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        let ctx = NSGraphicsContext(bitmapImageRep: rep)!
        NSGraphicsContext.current = ctx
        ctx.cgContext.clear(CGRect(x: 0, y: 0, width: px, height: px))
        image.draw(in: NSRect(x: 0, y: 0, width: px, height: px),
                   from: .zero, operation: .sourceOver, fraction: 1.0)
        ctx.flushGraphics()
        NSGraphicsContext.restoreGraphicsState()

        if paint != "keep", let data = rep.bitmapData {
            let nonPremultiplied = rep.bitmapFormat.contains(.alphaNonpremultiplied)
            for y in 0..<rep.pixelsHigh {
                for x in 0..<rep.pixelsWide {
                    let p = data + y * rep.bytesPerRow + x * 4
                    let alpha = p[3]
                    // Pure black, or white for dark backgrounds. Premultiplied data must
                    // keep colour <= alpha, so white is scaled by alpha there.
                    let value: UInt8 = paint == "white" ? (nonPremultiplied ? 255 : alpha) : 0
                    p[0] = value; p[1] = value; p[2] = value
                }
            }
        }

        guard let png = rep.representation(using: .png, properties: [:]) else { die("PNG encode failed for \(outPath)") }
        do { try png.write(to: URL(fileURLWithPath: outPath)) } catch { die("write failed: \(outPath)") }
        print("wrote \(outPath) (\(px)x\(px))")
    }
} else if mode == "pdf" {
    guard args.count == 5, let points = Double(args[4]) else { die("usage: pdf <svg> <out.pdf> <points>") }
    let outPath = args[3]
    var box = CGRect(x: 0, y: 0, width: points, height: points)
    let data = NSMutableData()
    guard let consumer = CGDataConsumer(data: data as CFMutableData),
          let pdf = CGContext(consumer: consumer, mediaBox: &box, nil) else { die("PDF context failed") }
    pdf.beginPDFPage(nil)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(cgContext: pdf, flipped: false)
    image.draw(in: box, from: .zero, operation: .sourceOver, fraction: 1.0)
    NSGraphicsContext.restoreGraphicsState()
    pdf.endPDFPage()
    pdf.closePDF()
    do { try (data as Data).write(to: URL(fileURLWithPath: outPath)) } catch { die("write failed: \(outPath)") }
    print("wrote \(outPath) (\(points) pt)")
} else {
    die("unknown mode \(mode)")
}
