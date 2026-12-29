import CoreGraphics
// The biggest mode the screen has, a sharp (HiDPI) one first when it leaves room for the window.
let d = CGMainDisplayID()
let o = [kCGDisplayShowDuplicateLowResolutionModes: kCFBooleanTrue] as CFDictionary
let all = (CGDisplayCopyAllDisplayModes(d, o) as! [CGDisplayMode]).filter { $0.isUsableForDesktopGUI() }
print(Set(all.map { "\($0.width)x\($0.height)@\($0.pixelWidth / $0.width)" }).sorted())
let fit = all.filter { $0.width >= 1600 && $0.width <= 2000 }
let best = fit.max { ($0.pixelWidth, $0.width) < ($1.pixelWidth, $1.width) } ?? all.max { $0.width < $1.width }!
var c: CGDisplayConfigRef?
CGBeginDisplayConfiguration(&c)
CGConfigureDisplayWithDisplayMode(c, d, best, nil)
print("set", best.width, best.height, best.pixelWidth, CGCompleteDisplayConfiguration(c, .forSession).rawValue)
