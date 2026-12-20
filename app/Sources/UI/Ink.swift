import AppKit
import SwiftUI

/// "Ink": the whole visual language in one place. Pure monochrome; grays exist only as opacities of the ink.
/// Windows follow the system appearance (black surface + white ink, or inverted); the pill is always black.
enum Ink {
    // Surfaces and ink, resolved per appearance.
    static let surface = dynamic(dark: 0x0A0A0A, light: 0xFAFAFA)
    static let raised = dynamic(dark: 0x141414, light: 0xFFFFFF)
    static let ink = dynamic(dark: 0xFFFFFF, light: 0x0A0A0A)
    static let inverse = dynamic(dark: 0x0A0A0A, light: 0xFFFFFF)
    static var secondary: Color { ink.opacity(0.64) }
    static var tertiary: Color { ink.opacity(0.40) }
    static var hairline: Color { ink.opacity(0.12) }
    static var wash: Color { ink.opacity(0.05) }

    // The pill never changes with appearance.
    static let pillBlack = Color(red: 0.039, green: 0.039, blue: 0.039)

    // Type scale (8 pt grid for spacing; sizes chosen for optical rhythm).
    static func display(_ size: CGFloat) -> Font { .system(size: size, weight: .semibold) }
    static func text(_ size: CGFloat = 13, _ weight: Font.Weight = .regular) -> Font { .system(size: size, weight: weight) }
    static func mono(_ size: CGFloat = 12, _ weight: Font.Weight = .regular) -> Font {
        .system(size: size, weight: weight, design: .monospaced)
    }
    /// Tight tracking for display sizes, roughly -2% of the point size.
    static func tracking(_ size: CGFloat) -> CGFloat { -size * 0.022 }

    // Motion.
    static let spring = Animation.spring(response: 0.36, dampingFraction: 0.86)
    static let quick = Animation.spring(response: 0.26, dampingFraction: 0.9)

    private static func dynamic(dark: UInt32, light: UInt32) -> Color {
        Color(nsColor: NSColor(name: nil) { appearance in
            let hex = appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? dark : light
            return NSColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
                           blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
        })
    }
}

extension View {
    /// SF Pro Display heading: semibold, tight tracking.
    func inkHeading(_ size: CGFloat) -> some View {
        font(Ink.display(size)).tracking(Ink.tracking(size)).foregroundStyle(Ink.ink)
    }
}

// MARK: - Small shared pieces

/// A key drawn as a keycap: SF Pro Text label, hairline outline, a slightly heavier bottom edge.
struct Keycap: View {
    let label: String
    var size: CGFloat = 11
    var ink: Color = Ink.ink

    var body: some View {
        Text(label)
            .font(Ink.text(size, .medium))
            .foregroundStyle(ink)
            .padding(.horizontal, size * 0.62)
            .frame(minWidth: size * 2.2, minHeight: size * 2)
            .background(
                RoundedRectangle(cornerRadius: size * 0.45, style: .continuous)
                    .fill(ink.opacity(0.06))
            )
            .overlay(
                RoundedRectangle(cornerRadius: size * 0.45, style: .continuous)
                    .strokeBorder(ink.opacity(0.22), lineWidth: 1)
            )
            .overlay(alignment: .bottom) {
                RoundedRectangle(cornerRadius: 1).fill(ink.opacity(0.22))
                    .frame(height: 1).padding(.horizontal, size * 0.4).offset(y: -1.5)
            }
            .fixedSize()
    }
}

/// "+ coyote time": SF Pro Text 13 at 64%, no outline, a faint ink fill.
struct TermChip: View {
    let term: String
    var ink: Color = Ink.ink
    var fill: Double = 0.07

    var body: some View {
        Text("+ \(term)")
            .font(Ink.text(13))
            .foregroundStyle(ink.opacity(0.64))
            .lineLimit(1)
            .fixedSize()
            .padding(.horizontal, 9)
            .frame(height: 24)
            .background(Capsule().fill(ink.opacity(fill)))
    }
}

/// The brand stroke: a wave that settles into a straight line. Used in the menu bar and in empty states.
struct SettleWave: Shape {
    /// 0 = full wave across, 1 = the logo (wave on the left resolving to a line on the right).
    var settle: CGFloat = 1
    var animatableData: CGFloat { get { settle } set { settle = newValue } }

    func path(in r: CGRect) -> Path {
        var p = Path()
        let steps = 96
        for i in 0...steps {
            let t = CGFloat(i) / CGFloat(steps)
            // Amplitude fades out along x: full wave at the left, flat from ~60% on.
            let reach = 1 - settle * 0.42
            let env = settle == 0 ? 1 : pow(max(0, 1 - t / reach), 0.9)
            let y = r.midY - sin(t * .pi * 5) * r.height * 0.5 * env
            let pt = CGPoint(x: r.minX + t * r.width, y: y)
            i == 0 ? p.move(to: pt) : p.addLine(to: pt)
        }
        return p
    }
}

/// A check that draws itself in (trim), for permission ticks and "pasted".
struct DrawnCheck: Shape {
    var progress: CGFloat = 1
    var animatableData: CGFloat { get { progress } set { progress = newValue } }
    func path(in r: CGRect) -> Path {
        var p = Path()
        p.move(to: CGPoint(x: r.minX + r.width * 0.12, y: r.minY + r.height * 0.54))
        p.addLine(to: CGPoint(x: r.minX + r.width * 0.40, y: r.minY + r.height * 0.80))
        p.addLine(to: CGPoint(x: r.minX + r.width * 0.90, y: r.minY + r.height * 0.22))
        return p.trimmedPath(from: 0, to: progress)
    }
}

/// Button styles: a solid ink button and a quiet hairline one. No system bezels anywhere.
struct InkButtonStyle: ButtonStyle {
    var prominent = true
    var compact = false
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(Ink.text(compact ? 12 : 13, .medium))
            .foregroundStyle(prominent ? Ink.inverse : Ink.ink)
            .padding(.horizontal, compact ? 12 : 16)
            .frame(height: compact ? 28 : 32)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(prominent ? Ink.ink : Color.clear)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(prominent ? Color.clear : Ink.hairline, lineWidth: 1)
            )
            .opacity(enabled ? (configuration.isPressed ? 0.72 : 1) : 0.32)
            .contentShape(Rectangle())
    }
}

/// A text field drawn the Ink way: 28 pt, plain field inside a hairline box. `mono` only for literal values.
struct InkField: View {
    let placeholder: String
    @Binding var text: String
    var mono = true
    var secure = false
    var onSubmit: () -> Void = {}

    var body: some View {
        ZStack(alignment: .leading) {
            // Own placeholder: AppKit's placeholder ignores the ink opacity in some render paths.
            if text.isEmpty {
                // A hint, not a value: always SF Pro Text, even in a mono field.
                Text(placeholder).font(Ink.text(13)).foregroundStyle(Ink.tertiary).lineLimit(1).allowsHitTesting(false)
            }
            Group {
                if secure { SecureField("", text: $text) } else { TextField("", text: $text) }
            }
            .textFieldStyle(.plain)
            .foregroundStyle(Ink.ink)
            .onSubmit(onSubmit)
        }
        .font(mono ? Ink.mono(12) : Ink.text(13))
        .padding(.horizontal, 9)
        .frame(height: 28)
        .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(Ink.ink.opacity(0.16), lineWidth: 1))
    }
}

/// A two-state switch in ink: solid track when on; off is a hairline track with a white, shadowed knob in light
/// mode (a gray knob would read as disabled) and a 64% knob in dark mode.
struct InkSwitch: View {
    @Binding var isOn: Bool
    @Environment(\.colorScheme) private var scheme
    var body: some View {
        let light = scheme == .light
        Button { withAnimation(Ink.quick) { isOn.toggle() } } label: {
            ZStack(alignment: isOn ? .trailing : .leading) {
                Capsule().fill(isOn ? Ink.ink : Ink.ink.opacity(light ? 0.10 : 0.05))
                    .overlay(Capsule().strokeBorder(isOn ? Color.clear : Ink.hairline, lineWidth: 1))
                Circle().fill(isOn ? Ink.inverse : (light ? Color.white : Ink.secondary))
                    .shadow(color: .black.opacity(!isOn && light ? 0.22 : 0), radius: 1.5, y: 1)
                    .frame(width: 16, height: 16).padding(2)
            }
            .frame(width: 36, height: 20)
        }
        .buttonStyle(.plain)
    }
}

// MARK: - Word layout (word-by-word text)

/// Measures and wraps words with the same fonts SwiftUI uses, so every word can be placed (and animated) on its own.
enum WordLayout {
    struct Item { let index: Int; let x: CGFloat; let line: Int }
    struct Result { var items: [Item]; var lines: Int; var width: CGFloat }

    private static var cache: [String: CGFloat] = [:]

    static func nsFont(mono: Bool, size: CGFloat, medium: Bool = false) -> NSFont {
        let weight: NSFont.Weight = medium ? .medium : .regular
        return mono ? .monospacedSystemFont(ofSize: size, weight: weight) : .systemFont(ofSize: size, weight: weight)
    }

    static func width(_ word: String, mono: Bool, size: CGFloat, medium: Bool = false) -> CGFloat {
        let key = "\(mono ? "m" : "t")\(medium ? "M" : "")\(size)|\(word)"
        if let w = cache[key] { return w }
        // Fractional, not ceil: rounding every word up added ~1 pt per gap and made spacing visibly loose.
        let w = (word as NSString).size(withAttributes: [.font: nsFont(mono: mono, size: size, medium: medium)]).width
        if cache.count > 4000 { cache.removeAll() }
        cache[key] = w
        return w
    }

    /// "\n" tokens force a line break.
    static func layout(_ words: [String], mono: Bool, size: CGFloat, width: CGFloat, medium: Bool = false) -> Result {
        let space = Self.width(" ", mono: mono, size: size, medium: medium)
        var items: [Item] = [], x: CGFloat = 0, line = 0, maxX: CGFloat = 0, used = false
        for (i, w) in words.enumerated() {
            if w == "\n" {
                items.append(Item(index: i, x: 0, line: line))
                if used { line += 1; x = 0; used = false }
                continue
            }
            let ww = Self.width(w, mono: mono, size: size, medium: medium)
            if used, x + ww > width { line += 1; x = 0 }
            items.append(Item(index: i, x: x, line: line))
            x += ww + space
            maxX = max(maxX, x - space)
            used = true
        }
        return Result(items: items, lines: used ? line + 1 : line, width: min(maxX, width))
    }
}

// MARK: - Menu bar glyph

enum MenuBarGlyph {
    /// The logo glyph from the bundle (../brand/menubar*.svg): the word "slop" cut through, 36 x 18 pt.
    /// Recording shows it as a solid plate with the word knocked out. Falls back to the drawn wave.
    static func image(recording: Bool) -> NSImage {
        if let img = Bundle.main.image(forResource: recording ? "menubar-rec" : "menubar") {
            img.size = NSSize(width: 36, height: 18)
            img.isTemplate = true
            img.accessibilityDescription = recording ? "slopTranslate, listening" : "slopTranslate"
            return img
        }
        return drawn(recording: recording)
    }

    /// The brand mark tinted for SwiftUI (sidebar header).
    static var mark: NSImage? {
        guard let img = Bundle.main.image(forResource: "menubar") else { return nil }
        img.isTemplate = true
        return img
    }

    /// Template image: a wave on the left that resolves into a straight line, filling a 16 x 11 pt box with a
    /// 1.75 pt stroke so it holds its own next to system icons. Recording shortens the line and adds a solid dot.
    static func drawn(recording: Bool) -> NSImage {
        let size = NSSize(width: 18, height: 16)
        let img = NSImage(size: size, flipped: false) { rect in
            NSColor.black.setStroke()
            let stroke: CGFloat = 1.75
            let box = CGRect(x: 1, y: (rect.height - 11) / 2, width: 16, height: 11)
            let r = CGRect(x: box.minX + stroke / 2, y: box.minY, width: (recording ? 11 : 16) - stroke, height: box.height)
            // Sample the settling wave, then scale it so its tallest peak touches the box edges (minus the stroke).
            let steps = 80
            let raw: [CGFloat] = (0...steps).map { i in
                let t = CGFloat(i) / CGFloat(steps)
                let env = pow(max(0, 1 - t / 0.7), 1.1)
                return sin(t * .pi * 3.2) * env
            }
            let peak = raw.map(abs).max() ?? 1
            let amp = (r.height - stroke) / 2 / peak
            let path = NSBezierPath()
            for (i, v) in raw.enumerated() {
                let p = NSPoint(x: r.minX + CGFloat(i) / CGFloat(steps) * r.width, y: r.midY + v * amp)
                i == 0 ? path.move(to: p) : path.line(to: p)
            }
            path.lineWidth = stroke
            path.lineCapStyle = .round
            path.lineJoinStyle = .round
            path.stroke()
            if recording {
                NSColor.black.setFill()
                NSBezierPath(ovalIn: NSRect(x: box.maxX - 4.5, y: box.midY - 2.25, width: 4.5, height: 4.5)).fill()
            }
            return true
        }
        img.isTemplate = true
        img.accessibilityDescription = "slopTranslate"
        return img
    }
}

// MARK: - Mode names (user-facing; the engine keeps literal / sharpen / expand)

extension Mode {
    var displayName: String {
        switch self {
        case .literal: "Unslop"
        case .sharpen: "Cracked"
        case .expand: "Tryhard"
        }
    }
    var blurb: String {
        switch self {
        case .literal: "Cleans up your words. Nothing added."
        case .sharpen: "Says it like an expert. The default."
        case .expand: "The full detailed version."
        }
    }
}
