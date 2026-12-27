import Foundation
import Vision
import CoreImage
import CoreGraphics
import ImageIO

let args=CommandLine.arguments
let src=args[1], dest=args[2]
let context=CIContext(options:[.workingColorSpace:NSNull()])
let gray=CGColorSpaceCreateDeviceGray()
let people=VNGeneratePersonSegmentationRequest()
people.qualityLevel = .accurate
people.outputPixelFormat = kCVPixelFormatType_OneComponent8
let mode=args[3]
try FileManager.default.createDirectory(atPath:dest,withIntermediateDirectories:true)
func generate(_ n:Int) throws {
    let name=String(format:"%03d.png",n)
    let handler=VNImageRequestHandler(url:URL(fileURLWithPath:src+"/"+name),options:[:])
    var buf:CVPixelBuffer
    if mode=="people" {
        try handler.perform([people])
        guard let obs=people.results?.first else {return}
        buf=obs.pixelBuffer
    } else {
        let req=VNGenerateForegroundInstanceMaskRequest()
        try handler.perform([req])
        guard let obs=req.results?.first else {return}
        buf=try obs.generateScaledMaskForImage(forInstances:obs.allInstances,from:handler)
    }
    let m=CIImage(cvPixelBuffer:buf,options:[.colorSpace:NSNull()])
    let full=m.transformed(by:CGAffineTransform(scaleX:768/m.extent.width,y:1344/m.extent.height))
    try context.writePNGRepresentation(of:full,to:URL(fileURLWithPath:dest+"/"+name),format:.L8,colorSpace:gray)
}
for label in args.dropFirst(4) {
    let n=Int(label)!
    do { try autoreleasepool {try generate(n)} } catch {print(n,error)}
}
