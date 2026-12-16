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

picture("banner.png", width: 1000, height: 300) {
    NSGradient(starting: colour(0x4C8DFF, 0.24), ending: colour(0x4C8DFF, 0))!.draw(
        fromCenter: NSPoint(x: 150, y: 190), radius: 0, toCenter: NSPoint(x: 150, y: 190), radius: 420, options: [])
    bars(x: 770, y: 78, width: 24, gap: 14, heights: [46, 78, 62, 118, 92, 144], colour: colour(0x4C8DFF, 0.13))

    // The mark: a small terminal window with a graph.
    let tile = NSBezierPath(roundedRect: NSRect(x: 68, y: 122, width: 104, height: 104), xRadius: 24, yRadius: 24)
    colour(0x1B2333).setFill()
    tile.fill()
    colour(0xFFFFFF, 0.14).setStroke()
    tile.stroke()
    for (i, dot) in [0xFF95A4, 0xE8BA5C, 0x4ADE80].enumerated() {
        colour(dot).setFill()
        NSBezierPath(ovalIn: NSRect(x: 82 + CGFloat(i) * 13, y: 202, width: 8, height: 8)).fill()
    }
    bars(x: 84, y: 140, width: 9, gap: 5, heights: [18, 32, 25, 48, 38], colour: colour(0x4C8DFF))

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
