// Foreground cut-out using Apple's on-device Vision framework (macOS 14+).
// Usage: removebg <input image> <output png>
import CoreImage
import Foundation
import Vision

func fail(_ message: String, _ code: Int32) -> Never {
    FileHandle.standardError.write((message + "\n").data(using: .utf8)!)
    exit(code)
}

let args = CommandLine.arguments
guard args.count == 3 else { fail("usage: removebg <input> <output.png>", 2) }
let input = URL(fileURLWithPath: args[1])
let output = URL(fileURLWithPath: args[2])

guard let image = CIImage(contentsOf: input, options: [.applyOrientationProperty: true]) else {
    fail("Could not read the image.", 3)
}
let handler = VNImageRequestHandler(ciImage: image, options: [:])
let request = VNGenerateForegroundInstanceMaskRequest()
do { try handler.perform([request]) } catch { fail("Vision failed: \(error.localizedDescription)", 4) }
guard let result = request.results?.first, !result.allInstances.isEmpty else {
    fail("No main object was found in this image.", 5)
}
do {
    let buffer = try result.generateMaskedImage(ofInstances: result.allInstances, from: handler, croppedToInstancesExtent: true)
    let cut = CIImage(cvPixelBuffer: buffer)
    try CIContext().writePNGRepresentation(of: cut, to: output, format: .RGBA8, colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)
} catch {
    fail("Could not write the cut-out: \(error.localizedDescription)", 6)
}
