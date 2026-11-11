#!/usr/bin/env swift
// Prints the id of the largest on-screen window of the app with this name (default: gicio),
// for `screencapture -l` and demo/record/capture.sh.
import CoreGraphics
import Foundation

let name = CommandLine.arguments.dropFirst().first ?? "gicio"
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
let best = windows
    .filter { ($0[kCGWindowOwnerName as String] as? String) == name && ($0[kCGWindowLayer as String] as? Int) == 0 }
    .max { area($0) < area($1) }

func area(_ w: [String: Any]) -> Double {
    let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
    return (b["Width"] ?? 0) * (b["Height"] ?? 0)
}

guard let id = best?[kCGWindowNumber as String] as? Int else {
    FileHandle.standardError.write("no window of \(name) on screen\n".data(using: .utf8)!)
    exit(1)
}
print(id)
