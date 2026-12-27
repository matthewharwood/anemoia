import Foundation
import Vision
import CoreImage
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers

let context = CIContext(options:[.workingColorSpace:NSNull()])
let person = VNGeneratePersonSegmentationRequest()
person.qualityLevel = .accurate
person.outputPixelFormat = kCVPixelFormatType_OneComponent8
let mode = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "person"
let begin = CommandLine.arguments.count > 2 ? Int(CommandLine.arguments[2])! : 309
let end = CommandLine.arguments.count > 3 ? Int(CommandLine.arguments[3])! : 361
let dest = CommandLine.arguments.count > 4 ? CommandLine.arguments[4] : "/tmp/last-stop-masks"
try FileManager.default.createDirectory(atPath:dest,withIntermediateDirectories:true)
func generate(_ frame:Int) throws {
    let name = String(format:"%03d.png", frame)
    let file = URL(fileURLWithPath:CommandLine.arguments[5]+"/"+name)
    let out = URL(fileURLWithPath:dest+"/"+name)
    let handler = VNImageRequestHandler(url:file,options:[:])
    var buf:CVPixelBuffer
    if mode=="instance" {
        let req = VNGenerateForegroundInstanceMaskRequest()
        try handler.perform([req])
        guard let obs = req.results?.first else { throw NSError(domain:"no instance results",code:1) }
        buf = try obs.generateScaledMaskForImage(forInstances:obs.allInstances,from:handler)
    } else {
        try handler.perform([person])
        guard let obs = person.results?.first else { throw NSError(domain:"no people results",code:1) }
        buf = obs.pixelBuffer
    }
    let mask = CIImage(cvPixelBuffer:buf,options:[.colorSpace:NSNull()])
    let full = mask.transformed(by:CGAffineTransform(scaleX:768.0/mask.extent.width,y:1344.0/mask.extent.height))
    let gray = CGColorSpaceCreateDeviceGray()
    try context.writePNGRepresentation(of:full,to:out,format:.L8,colorSpace:gray)
    print("mask",frame,mask.extent,full.extent)
}
for frame in begin...end {
    try autoreleasepool {try generate(frame)}
}
