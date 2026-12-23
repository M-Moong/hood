// dmg 창 배경을 다시 그린다: swift scripts/dmg-background.swift
// 좌표는 pt, 왼쪽 위 기준. 아이콘 위치(tauri.conf.json dmg)와 맞춘다.
import AppKit

let size = NSSize(width: 660, height: 460)
let ink = NSColor(white: 0.13, alpha: 1)
let gray = NSColor(white: 0.43, alpha: 1)

func text(_ s: String, _ y: CGFloat, _ pt: CGFloat, _ color: NSColor, bold: Bool = false) {
  let a: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: pt, weight: bold ? .semibold : .regular),
    .foregroundColor: color,
  ]
  let w = (s as NSString).size(withAttributes: a).width
  (s as NSString).draw(at: NSPoint(x: (size.width - w) / 2, y: y), withAttributes: a)
}

func png(scale: Int) -> Data {
  let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: Int(size.width) * scale, pixelsHigh: Int(size.height) * scale,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  rep.size = size
  let cg = NSGraphicsContext(bitmapImageRep: rep)!.cgContext
  cg.translateBy(x: 0, y: size.height)
  cg.scaleBy(x: 1, y: -1)
  NSGraphicsContext.current = NSGraphicsContext(cgContext: cg, flipped: true)

  NSColor(white: 0.97, alpha: 1).setFill()
  NSRect(origin: .zero, size: size).fill()
  text("Hood를 응용 프로그램 폴더로 끌어다 놓으세요", 40, 17, ink, bold: true)

  let arrow = NSBezierPath()
  arrow.move(to: NSPoint(x: 290, y: 170))
  arrow.line(to: NSPoint(x: 368, y: 170))
  arrow.move(to: NSPoint(x: 355, y: 158))
  arrow.line(to: NSPoint(x: 368, y: 170))
  arrow.line(to: NSPoint(x: 355, y: 182))
  arrow.lineWidth = 2.5
  arrow.lineCapStyle = .round
  arrow.lineJoinStyle = .round
  NSColor(white: 0.6, alpha: 1).setStroke()
  arrow.stroke()

  NSColor(white: 0.85, alpha: 1).setFill()
  NSRect(x: 60, y: 282, width: 540, height: 1).fill()
  text("처음 열 때 macOS가 막으면", 302, 14, ink, bold: true)
  text("1.  경고 창에서 ‘휴지통으로 이동’ 말고 ‘완료’ 누르기", 332, 13, ink, bold: true)
  text("2.  시스템 설정 → 개인정보 보호 및 보안 열기", 356, 13, gray)
  text("3.  아래로 내려 ‘그래도 열기’ 누르기", 380, 13, gray)
  return rep.representation(using: .png, properties: [:])!
}

let tmp = FileManager.default.temporaryDirectory
let files = [1, 2].map { tmp.appendingPathComponent("hood-dmg-\($0)x.png") }
for (i, f) in files.enumerated() { try png(scale: i + 1).write(to: f) }
// 1x·2x를 한 TIFF에 담아야 Retina에서 선명하다.
let p = try Process.run(
  URL(fileURLWithPath: "/usr/bin/tiffutil"),
  arguments: ["-cathidpicheck", files[0].path, files[1].path, "-out", "src-tauri/dmg/background.tiff"])
p.waitUntilExit()
exit(p.terminationStatus)
