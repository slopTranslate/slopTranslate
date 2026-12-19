import AppKit

// `slopTranslate --pipeline-test <audio>` runs the full pipeline headless; anything else starts the menu bar app.
let args = CommandLine.arguments
if let i = args.firstIndex(of: "--pipeline-test") {
    let path = args.indices.contains(i + 1) ? args[i + 1] : ""
    Task { @MainActor in exit(await PipelineTest.run(audioPath: path, args: args)) }
    dispatchMain()
} else if let i = args.firstIndex(of: "--context-test") {
    let delay = args.indices.contains(i + 1) ? Double(args[i + 1]) ?? 0 : 0
    Task { @MainActor in exit(await ContextTest.run(delay: delay)) }
    dispatchMain()
} else if let i = args.firstIndex(of: "--design-preview") {
    // Hidden: renders every pill state and window to PNG offscreen. No permissions, no visible window.
    let out = args.indices.contains(i + 1) ? args[i + 1] : "design-preview"
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)
    exit(MainActor.assumeIsolated { DesignPreview.run(outDir: out) })
} else if args.contains("--pill-demo") {
    let app = NSApplication.shared
    let demo = MainActor.assumeIsolated { PillDemo() }
    app.delegate = demo
    app.setActivationPolicy(.accessory)
    app.run()
} else {
    let app = NSApplication.shared
    let delegate = MainActor.assumeIsolated { AppDelegate() }
    app.delegate = delegate
    app.setActivationPolicy(.accessory)
    app.run()
}
