// Render the Atlas and Orrery marks directly into macOS icon sizes.
import AppKit
let root = URL(fileURLWithPath: CommandLine.arguments[1])
let gold = NSColor(srgbRed: 1, green: 0.81, blue: 0.48, alpha: 1)
let sky = NSColor(srgbRed: 0.52, green: 0.9, blue: 0.83, alpha: 1)
let black = NSColor(srgbRed: 0.04, green: 0.07, blue: 0.1, alpha: 1)
let jade = NSColor(srgbRed: 0.09, green: 0.35, blue: 0.35, alpha: 1)
let violet = NSColor(srgbRed: 0.28, green: 0.23, blue: 0.42, alpha: 1)
func draw(studio: Bool, size: CGFloat) {
    let transform = NSAffineTransform()
    transform.scale(by: size / 1024)
    transform.concat()
    let tile = NSBezierPath(roundedRect: NSRect(x: 98, y: 98, width: 828, height: 828), xRadius: 188, yRadius: 188)
    NSGradient(colors: [studio ? violet : jade, black])!.draw(in: tile,angle: -74)
    NSColor.white.withAlphaComponent(0.16).setStroke()
    tile.lineWidth = 6
    tile.stroke()
    let line: CGFloat = size >= 128 ? 13 : size >= 48 ? 22 : 32
    func ring(_ r: CGFloat, _ color: NSColor, _ width: CGFloat) {
        let orbit = NSBezierPath(ovalIn: NSRect(x:512-r,y:512-r,width:r*2,height:r*2))
        color.setStroke()
        orbit.lineWidth = width
        orbit.stroke()
    }
    func path(_ points: [(Int,Int)], _ color: NSColor, _ fill: NSColor? = nil) {
        let p = NSBezierPath()
        for (i,q) in points.enumerated(){
            let a = NSPoint(x:q.0,y:q.1)
            if i==0 { p.move(to:a) } else { p.line(to:a) }
        }
        if let fill {p.close();fill.setFill();p.fill()}
        color.setStroke()
        p.lineWidth = line
        p.lineJoinStyle = .round
        p.lineCapStyle = .round
        p.stroke()
    }
    ring(285, gold.withAlphaComponent(studio ? 0.54 : 0.92),line)
    if size >= 96 {ring(311,gold.withAlphaComponent(0.5),5)}
    if studio {
        for j in [-135,0,135] {
            path([(512,378+j),(777,512+j),(512,646+j),(247,512+j)],j==135 ? gold : sky,j==135 ? violet : black)
        }
        path([(429,647),(512,691),(595,647),(512,603)],gold,gold)
    } else {
        ring(167,sky.withAlphaComponent(0.73),line)
        path([(512,169),(574,450),(855,512),(574,574),(512,855),(450,574),(169,512),(450,450)],gold,black)
        path([(512,448),(576,512),(512,576),(448,512)],gold,gold)
        if size>=64 {
            for x in [310,714] {for y in [310,714] {
                path([(x-19,y),(x,y+19),(x+19,y),(x,y-19)],sky,sky)
            }}
        }
    }
}
for (name,studio) in [("Game",false),("Studio",true)] {
    let dir = root.appendingPathComponent(name+".iconset")
    try FileManager.default.createDirectory(at:dir,withIntermediateDirectories:true)
    for base in [16,32,128,256,512] {
        for scale in [1,2] {
            let px = base*scale
            let rep = NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:px,pixelsHigh:px,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
            NSGraphicsContext.saveGraphicsState()
            NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep:rep)!
            draw(studio:studio,size:CGFloat(px))
            NSGraphicsContext.restoreGraphicsState()
            let file = "icon_\(base)x\(base)" + (scale==1 ? "" : "@2x") + ".png"
            try rep.representation(using:.png,properties:[:])!.write(to:dir.appendingPathComponent(file))
        }
    }
}
