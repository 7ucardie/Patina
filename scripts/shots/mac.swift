// What the shell cannot do for scripts/shots/shots.sh: a bigger screen, a click, and the number of a window.
import CoreGraphics
import Foundation

let args = CommandLine.arguments
switch args[1] {
case "screen":
    // GitHub's Macs start at 1024 x 768, too small for the window.
    let all = CGDisplayCopyAllDisplayModes(CGMainDisplayID(), nil) as! [CGDisplayMode]
    let big = all.max { $0.width < $1.width }!
    var config: CGDisplayConfigRef?
    CGBeginDisplayConfiguration(&config)
    CGConfigureDisplayWithDisplayMode(config, CGMainDisplayID(), big, nil)
    CGCompleteDisplayConfiguration(config, .forSession)
    print("screen", big.width, big.height)
case "click", "move":
    let at = CGPoint(x: Double(args[2])!, y: Double(args[3])!)
    let steps: [CGEventType] = args[1] == "move" ? [.mouseMoved] : [.mouseMoved, .leftMouseDown, .leftMouseUp]
    for step in steps {
        CGEvent(mouseEventSource: nil, mouseType: step, mouseCursorPosition: at, mouseButton: .left)?
            .post(tap: .cghidEventTap)
        usleep(150_000)
    }
case "window":
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    let mine = list.first {
        $0[kCGWindowOwnerPID as String] as? Int == Int(args[2])! && $0[kCGWindowLayer as String] as? Int == 0
    }
    guard let number = mine?[kCGWindowNumber as String] as? Int else { exit(1) }
    print(number)
default:
    exit(2)
}
