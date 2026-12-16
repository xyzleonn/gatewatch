// Draws the two README pictures, the banner and the demo screen:
//   FRAME=/tmp/frame.tsv cargo test -q export_demo -- --ignored
//   swift scripts/pictures.swift /tmp/frame.tsv docs/img
import AppKit

let frameFile = CommandLine.arguments[1]
let folder = CommandLine.arguments[2]

func colour(_ hex: Int, _ alpha: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255,
            blue: CGFloat(hex & 255) / 255, alpha: alpha)
}

/// A rounded card, drawn at twice the size for Retina screens.
func picture(_ name: String, width: CGFloat, height: CGFloat, draw: () -> Void) {
    let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: Int(width) * 2, pixelsHigh: Int(height) * 2, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0)!
    bitmap.size = NSSize(width: width, height: height)
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
    let card = NSBezierPath(roundedRect: NSRect(x: 1, y: 1, width: width - 2, height: height - 2), xRadius: 24, yRadius: 24)
    NSGraphicsContext.saveGraphicsState()
    card.addClip()
    NSGradient(starting: colour(0x0E1521), ending: colour(0x0A0E16))!.draw(in: card.bounds, angle: -90)
    draw()
    NSGraphicsContext.restoreGraphicsState()
    colour(0xFFFFFF, 0.10).setStroke()
    card.lineWidth = 1
    card.stroke()
    try! bitmap.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "\(folder)/\(name)"))
}

func write(_ text: String, x: CGFloat, y: CGFloat, size: CGFloat, weight: NSFont.Weight, colour: NSColor,
           spacing: CGFloat = 0) {
    NSAttributedString(string: text, attributes: [
        .font: NSFont.systemFont(ofSize: size, weight: weight), .foregroundColor: colour, .kern: spacing,
    ]).draw(at: NSPoint(x: x, y: y))
}

func bars(x: CGFloat, y: CGFloat, width: CGFloat, gap: CGFloat, heights: [CGFloat], colour: NSColor) {
    colour.setFill()
    for (i, height) in heights.enumerated() {
        NSBezierPath(roundedRect: NSRect(x: x + CGFloat(i) * (width + gap), y: y, width: width, height: height),
                     xRadius: width / 2.5, yRadius: width / 2.5).fill()
    }
}

func rounded(_ rect: NSRect, _ radius: CGFloat) -> NSBezierPath {
    NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius)
}

/// Draws something with a shadow or glow. Shadows ignore the Retina scale, hence the doubling.
func shadowed(_ tint: NSColor, blur: CGFloat, down: CGFloat = 0, draw: () -> Void) {
    NSGraphicsContext.saveGraphicsState()
    let shadow = NSShadow()
    shadow.shadowColor = tint
    shadow.shadowBlurRadius = blur * 2
    shadow.shadowOffset = NSSize(width: 0, height: -down * 2)
    shadow.set()
    draw()
    NSGraphicsContext.restoreGraphicsState()
}

func clipped(to path: NSBezierPath, draw: () -> Void) {
    NSGraphicsContext.saveGraphicsState()
    path.addClip()
    draw()
    NSGraphicsContext.restoreGraphicsState()
}

/// The mark: a terminal as a small device, a metal frame around a glass screen.
func mark(in tile: NSRect) {
    let body = rounded(tile, 28)
    shadowed(colour(0x000000, 0.75), blur: 14, down: 10) {
        colour(0x2B3240).setFill()
        body.fill()
    }
    NSGradient(colors: [colour(0x8D97A8), colour(0x4D5667), colour(0x2A303D), colour(0x454E60)],
               atLocations: [0, 0.18, 0.8, 1], colorSpace: .sRGB)!.draw(in: body, angle: -90)
    colour(0xFFFFFF, 0.18).setStroke()
    let rim = rounded(tile.insetBy(dx: 0.75, dy: 0.75), 27.25)
    rim.lineWidth = 0.75
    rim.stroke()

    // The screen sits a little below the frame.
    let glass = tile.insetBy(dx: 7, dy: 7)
    let screen = rounded(glass, 21)
    colour(0x000000, 0.85).setStroke()
    screen.lineWidth = 3
    screen.stroke()
    NSGradient(starting: colour(0x111C30), ending: colour(0x04060B))!.draw(in: screen, angle: -90)

    clipped(to: screen) {
        NSGradient(starting: colour(0x4C8DFF, 0.18), ending: colour(0x4C8DFF, 0))!.draw(
            fromCenter: NSPoint(x: tile.midX, y: glass.minY), radius: 0,
            toCenter: NSPoint(x: tile.midX, y: glass.minY), radius: 82, options: [])
        colour(0x9DBDFF, 0.07).setFill()
        for i in 1...3 {
            NSRect(x: glass.minX, y: glass.minY + 14 + CGFloat(i) * 17, width: glass.width, height: 0.75).fill()
        }

        for (i, height) in [20, 36, 28, 56, 44].enumerated() {
            let bar = NSRect(x: glass.minX + 15 + CGFloat(i) * 16, y: glass.minY + 14, width: 11, height: CGFloat(height))
            let shape = rounded(bar, 3.5)
            shadowed(colour(0x4C8DFF, 0.40), blur: 4) {
                colour(0x4C8DFF).setFill()
                shape.fill()
            }
            NSGradient(colors: [colour(0x2457C9), colour(0x4C8DFF), colour(0x8DB8FF)])!.draw(in: shape, angle: 90)
        }

        for (i, dot) in [0xFF6B7D, 0xF2B640, 0x35D46F].enumerated() {
            let lamp = rounded(NSRect(x: glass.minX + 13 + CGFloat(i) * 13, y: glass.maxY - 18, width: 8, height: 8), 4)
            shadowed(colour(dot, 0.3), blur: 2) {
                colour(dot).setFill()
                lamp.fill()
            }
            NSGradient(starting: colour(0xFFFFFF, 0.3), ending: colour(0xFFFFFF, 0))!.draw(
                in: lamp, relativeCenterPosition: NSPoint(x: -0.3, y: 0.45))
        }

        // Reflection on the glass.
        let shine = NSBezierPath()
        shine.move(to: NSPoint(x: glass.minX, y: glass.maxY))
        shine.line(to: NSPoint(x: glass.maxX, y: glass.maxY))
        shine.line(to: NSPoint(x: glass.maxX, y: glass.midY + 24))
        shine.curve(to: NSPoint(x: glass.minX, y: glass.midY - 14),
                    controlPoint1: NSPoint(x: glass.midX + 18, y: glass.midY + 20),
                    controlPoint2: NSPoint(x: glass.midX - 24, y: glass.midY + 2))
        shine.close()
        NSGradient(starting: colour(0xFFFFFF, 0.05), ending: colour(0xFFFFFF, 0))!.draw(in: shine, angle: -90)
    }
}

picture("banner.png", width: 1000, height: 300) {
    NSGradient(starting: colour(0x4C8DFF, 0.24), ending: colour(0x4C8DFF, 0))!.draw(
        fromCenter: NSPoint(x: 150, y: 190), radius: 0, toCenter: NSPoint(x: 150, y: 190), radius: 420, options: [])
    bars(x: 770, y: 78, width: 24, gap: 14, heights: [46, 78, 62, 118, 92, 144], colour: colour(0x4C8DFF, 0.13))

    mark(in: NSRect(x: 54, y: 112, width: 120, height: 120))

    write("gatewatch", x: 196, y: 157, size: 52, weight: .semibold, colour: colour(0xF1F5F9))
    write("Dein Server im Terminal: Verkehr, Geräte und Dienste auf einen Blick", x: 198, y: 126, size: 18,
          weight: .regular, colour: colour(0xAAB9D0))
    write("RUST  ·  RATATUI  /  NUR LESEND  /  ÜBER SSH", x: 198, y: 62, size: 12,
          weight: .semibold, colour: colour(0x6EA3FF, 0.85), spacing: 1.6)
}

// The demo screen, cell by cell. Block characters are drawn as rectangles,
// so that the graphs have no seams.
let cells = try! String(contentsOfFile: frameFile, encoding: .utf8).split(separator: "\n")
    .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
let columns = cells.map { Int($0[0])! }.max()! + 1
let rows = cells.map { Int($0[1])! }.max()! + 1
let cellWidth: CGFloat = 8.4, cellHeight: CGFloat = 17, margin: CGFloat = 24
let size = NSSize(width: (CGFloat(columns) * cellWidth + 2 * margin).rounded(.up),
                  height: CGFloat(rows) * cellHeight + 2 * margin)

// Rows with a gauge keep a gap above and below their bar.
let gauges = Set(cells.filter { $0[2] == "░" }.map { $0[1] })

picture("demo.png", width: size.width, height: size.height) {
    for cell in cells {
        let x = margin + CGFloat(Int(cell[0])!) * cellWidth
        let y = size.height - margin - CGFloat(Int(cell[1])! + 1) * cellHeight
        let symbol = cell[2], tint = colour(Int(cell[3], radix: 16)!)
        if symbol == " " || symbol.isEmpty { continue }
        let code = Int(symbol.unicodeScalars.first!.value)
        if symbol == "█" && gauges.contains(cell[1]) {
            tint.setFill()
            NSRect(x: x, y: y + 3, width: cellWidth + 0.3, height: cellHeight - 6).fill()
        } else if (0x2581...0x2588).contains(code) {
            tint.setFill()
            NSRect(x: x, y: y, width: cellWidth + 0.3, height: cellHeight * CGFloat(code - 0x2580) / 8).fill()
        } else if symbol == "░" {
            tint.withAlphaComponent(0.3).setFill()
            NSRect(x: x, y: y + 3, width: cellWidth + 0.3, height: cellHeight - 6).fill()
        } else {
            let font = NSFont(name: cell[4] == "1" ? "Menlo-Bold" : "Menlo", size: 14)!
            NSAttributedString(string: symbol, attributes: [.font: font, .foregroundColor: tint])
                .draw(at: NSPoint(x: x, y: y))
        }
    }
}
