//! Ұмытпаймыз: a 24-second memorial reel about the Alash intelligentsia shot in 1937–1938.
//!
//! Timeline:
//!   0.0–3.2   hook: «Олардың кінәсі не еді?» is on screen from the very first frame
//!   3.2–14.0  six names light up one by one as a constellation of candles
//!   14.0–19.5 «Кінәсі — ұлтын сүйді. Тілін сүйді. Халқына білім берді.»
//!   19.5–24.0 «ҰМЫТПАЙМЫЗ» and a call to comment
use fframes::{
    AudioMap, AudioTimestamp, AudioTrack, Color, Duration, FFramesContext, Frame, Svgr,
    Video, include_media_dir,
};

include_media_dir!(pub struct AlashReelMedia, "media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
const W: f32 = WIDTH as f32;
const H: f32 = HEIGHT as f32;

const DISPLAY: &str = "Inter Display";
const TEXT: &str = "Inter";

const BG: &str = "#0b0a0f";
const INK: &str = "#f5efe6";
const MUTED: &str = "#8a8178";
const AMBER: &str = "#f2b53a";

/// Name, years. Everyone here was shot in 1937–1938.
const NAMES: [(&str, &str, &str); 6] = [
    ("Ахмет", "Байтұрсынұлы", "1872 – 1937"),
    ("Әлихан", "Бөкейхан", "1866 – 1937"),
    ("Мағжан", "Жұмабаев", "1893 – 1938"),
    ("Сәкен", "Сейфуллин", "1894 – 1938"),
    ("Ілияс", "Жансүгіров", "1894 – 1938"),
    ("Бейімбет", "Майлин", "1894 – 1938"),
];
const NAME_START: f32 = 3.4;
const NAME_STEP: f32 = 1.7;

/// Second at which the «Кінәсі» block starts; the names dim then.
const GUILT_AT: f32 = 14.0;
const FINAL_AT: f32 = 19.5;
const END: f32 = 24.0;

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}
fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}
/// Deterministic pseudo-random number in 0..1.
fn hash(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(747_796_405).wrapping_add(salt.wrapping_mul(2_891_336_453));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Node position of name `i`: a zig-zag down the screen.
fn node(i: usize) -> (f32, f32) {
    let x = if i % 2 == 0 { 150.0 } else { W - 150.0 };
    let y = 500.0 + i as f32 * 222.0;
    (x, y)
}

#[derive(Debug)]
pub struct AlashReelVideo<'a> {
    pub media: &'a AlashReelMedia,
    pub handle: String,
}

impl<'a> AlashReelVideo<'a> {
    pub fn new(media: &'a AlashReelMedia, handle: &str) -> Self {
        Self { media, handle: handle.to_string() }
    }
}

impl Video for AlashReelVideo<'_> {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(END)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new(
            "drone.wav",
            AudioTimestamp::Second(0.)..AudioTimestamp::Eof,
        )
        .fade_out(1.0)])
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let mut layers: Vec<Svgr<'a>> = Vec::new();

        // ---------- background: warm glow and rising ash ----------
        let glow_y = H * 0.42 - t * 6.0;
        layers.push(fframes::svgr!(
            <circle cx={W / 2.} cy={glow_y} r={900.} fill="url(#warm)" />
        ));
        for i in 0..70u32 {
            let speed = 18.0 + hash(i, 1) * 40.0;
            let x = hash(i, 2) * W + (t * 0.6 + hash(i, 3) * 6.0).sin() * 14.0;
            let y = (hash(i, 4) * (H + 80.0) - t * speed).rem_euclid(H + 80.0) - 40.0;
            let r = 1.2 + hash(i, 5) * 2.6;
            let o = 0.12 + hash(i, 6) * 0.35;
            layers.push(fframes::svgr!(
                <circle cx={x} cy={y} r={r} fill={AMBER} opacity={o} />
            ));
        }

        // ---------- top line: dates and handle (always visible) ----------
        let fade_end = 1.0 - ramp(t, END - 0.8, END);
        layers.push(fframes::svgr!(
            <g opacity={fade_end}>
                <text x={W / 2.} y={150.} font-family={TEXT} font-size={34.} font-weight={600} fill={AMBER} text-anchor="middle" letter-spacing="10">
                    "1937 · 1938"
                </text>
                <text x={W / 2.} y={H - 70.} font-family={TEXT} font-size={30.} font-weight={500} fill={MUTED} text-anchor="middle">
                    {self.handle.as_str()}
                </text>
            </g>
        ));

        // ---------- 1. hook: visible on frame 0, slowly pushes in, then leaves ----------
        if t < 3.8 {
            let out = smooth(ramp(t, 2.8, 3.4));
            let scale = 1.0 + t * 0.025;
            let lift = -out * 120.0;
            let (cx, cy) = (W / 2., H * 0.46);
            let underline = ease_out(ramp(t, 0.15, 0.9)) * 520.0 + 1.0;
            layers.push(fframes::svgr!(
                <g opacity={1.0 - out} transform={format!("translate({cx} {}) scale({scale}) translate({} {})", cy + lift, -cx, -cy)}>
                    <text x={cx} y={cy - 150.} font-family={DISPLAY} font-size={150.} font-weight={900} fill={INK} text-anchor="middle">
                        "Олардың"
                    </text>
                    <text x={cx} y={cy + 20.} font-family={DISPLAY} font-size={170.} font-weight={900} fill={AMBER} text-anchor="middle">
                        "кінәсі"
                    </text>
                    <rect x={cx - underline / 2.} y={cy + 55.} width={underline} height={12.} rx={6.} fill={AMBER} />
                    <text x={cx} y={cy + 230.} font-family={DISPLAY} font-size={150.} font-weight={900} fill={INK} text-anchor="middle">
                        "не еді?"
                    </text>
                </g>
            ));
        }

        // ---------- 2. constellation of names ----------
        if t >= NAME_START - 0.2 {
            let dim = 1.0 - 0.85 * smooth(ramp(t, GUILT_AT - 0.3, GUILT_AT + 0.5));
            let gone = 1.0 - smooth(ramp(t, FINAL_AT - 0.4, FINAL_AT + 0.2));
            let mut group: Vec<Svgr<'a>> = Vec::new();

            // Connecting lines draw from one candle to the next.
            for i in 1..NAMES.len() {
                let at = NAME_START + NAME_STEP * i as f32 - 0.5;
                let p = ease_out(ramp(t, at, at + 0.55));
                if p <= 0.0 {
                    continue;
                }
                let (x0, y0) = node(i - 1);
                let (x1, y1) = node(i);
                let (xe, ye) = (x0 + (x1 - x0) * p, y0 + (y1 - y0) * p);
                group.push(fframes::svgr!(
                    <line x1={x0} y1={y0} x2={xe} y2={ye} stroke={AMBER} stroke-width={2.} opacity={0.35} />
                ));
            }

            for (i, (first, last, years)) in NAMES.iter().enumerate() {
                let at = NAME_START + NAME_STEP * i as f32;
                let p = ease_out(ramp(t, at, at + 0.7));
                if p <= 0.0 {
                    continue;
                }
                let (x, y) = node(i);
                let left = i % 2 == 0;
                let anchor = if left { "start" } else { "end" };
                let tx = if left { x + 70.0 } else { x - 70.0 };
                let slide = (1.0 - p) * if left { 60.0 } else { -60.0 };
                // Candle flicker: each node breathes at its own rate.
                let flicker = 0.85 + 0.15 * (t * (5.0 + i as f32 * 0.9) + i as f32).sin();
                let flash = 1.0 + 1.6 * (1.0 - ramp(t, at, at + 0.6));
                group.push(fframes::svgr!(
                    <g>
                        <circle cx={x} cy={y} r={70. * flicker * flash.min(1.6)} fill="url(#candle)" opacity={p} />
                        <circle cx={x} cy={y} r={9. * p} fill="#fff3d6" />
                        <g opacity={p} transform={format!("translate({slide} 0)")}>
                            <text x={tx} y={y - 22.} font-family={TEXT} font-size={40.} font-weight={500} fill={MUTED} text-anchor={anchor}>
                                {*first}
                            </text>
                            <text x={tx} y={y + 38.} font-family={DISPLAY} font-size={68.} font-weight={700} fill={INK} text-anchor={anchor}>
                                {*last}
                            </text>
                            <text x={tx} y={y + 88.} font-family={TEXT} font-size={32.} font-weight={600} fill={AMBER} text-anchor={anchor} letter-spacing="3">
                                {*years}
                            </text>
                        </g>
                    </g>
                ));
            }
            layers.push(fframes::svgr!(<g opacity={dim * gone}>{group}</g>));
        }

        // ---------- 3. «Кінәсі — ...» ----------
        if t >= GUILT_AT && t < FINAL_AT + 0.3 {
            let out = smooth(ramp(t, FINAL_AT - 0.4, FINAL_AT + 0.1));
            let lines: [(&str, f32, &str, f32, u16, f32); 4] = [
                ("Кінәсі —", GUILT_AT + 0.2, MUTED, 64., 600, -260.),
                ("ұлтын сүйді.", GUILT_AT + 1.1, INK, 112., 900, -110.),
                ("Тілін сүйді.", GUILT_AT + 2.1, INK, 112., 900, 40.),
                ("Халқына білім берді.", GUILT_AT + 3.1, AMBER, 84., 900, 190.),
            ];
            let mut block: Vec<Svgr<'a>> = Vec::new();
            // A dark band so the text reads over the dimmed constellation.
            block.push(fframes::svgr!(
                <rect x={0.} y={H / 2. - 420.} width={W} height={760.} fill={BG} opacity={0.88 * smooth(ramp(t, GUILT_AT, GUILT_AT + 0.5))} />
            ));
            for (text, at, color, size, weight, dy) in lines {
                let p = ease_out(ramp(t, at, at + 0.5));
                if p <= 0.0 {
                    continue;
                }
                let rise = (1.0 - p) * 50.0;
                block.push(fframes::svgr!(
                    <text x={W / 2.} y={H / 2. + dy + rise} font-family={DISPLAY} font-size={size} font-weight={weight} fill={color} text-anchor="middle" opacity={p}>
                        {text}
                    </text>
                ));
            }
            layers.push(fframes::svgr!(<g opacity={1.0 - out}>{block}</g>));
        }

        // ---------- 4. finale ----------
        if t >= FINAL_AT - 0.1 {
            let p = ease_out(ramp(t, FINAL_AT, FINAL_AT + 0.9));
            let cta = ease_out(ramp(t, FINAL_AT + 1.4, FINAL_AT + 2.0));
            let scale = 1.05 - 0.07 * p + (t - FINAL_AT) * 0.006;
            let (cx, cy) = (W / 2., H * 0.47);
            let flicker = 0.9 + 0.1 * (t * 7.0).sin() * (t * 3.1).cos();
            layers.push(fframes::svgr!(
                <g opacity={fade_end}>
                    <circle cx={cx} cy={cy - 280.} r={240. * flicker} fill="url(#candle)" opacity={p} />
                    <ellipse cx={cx} cy={cy - 290.} rx={22.} ry={46. * flicker} fill="#ffe3a3" opacity={p} />
                    <ellipse cx={cx} cy={cy - 282.} rx={10.} ry={24. * flicker} fill="#fffaf0" opacity={p} />
                    <rect x={cx - 34.} y={cy - 240.} width={68.} height={150.} rx={8.} fill="#e9e0cf" opacity={p} />
                    <g opacity={p} transform={format!("translate({cx} {cy}) scale({scale}) translate({} {})", -cx, -cy)}>
                        <text x={cx} y={cy + 100.} font-family={DISPLAY} font-size={112.} font-weight={900} fill={INK} text-anchor="middle" letter-spacing="2">
                            "ҰМЫТПАЙМЫЗ"
                        </text>
                    </g>
                    <g opacity={cta}>
                        <text x={cx} y={cy + 300.} font-family={TEXT} font-size={44.} font-weight={600} fill={AMBER} text-anchor="middle">
                            "Қайсысын оқыдыңыз?"
                        </text>
                        <text x={cx} y={cy + 365.} font-family={TEXT} font-size={40.} font-weight={500} fill={MUTED} text-anchor="middle">
                            "Пікірде жазыңыз ↓"
                        </text>
                    </g>
                </g>
            ));
        }

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox={format!("0 0 {WIDTH} {HEIGHT}")} width={WIDTH} height={HEIGHT}>
                <defs>
                    <radialGradient id="warm" cx="0.5" cy="0.5" r="0.5">
                        <stop offset="0" stop-color="#3a2410" stop-opacity="0.85" />
                        <stop offset="1" stop-color="#3a2410" stop-opacity="0" />
                    </radialGradient>
                    <radialGradient id="candle" cx="0.5" cy="0.5" r="0.5">
                        <stop offset="0" stop-color="#ffcf6b" stop-opacity="0.75" />
                        <stop offset="0.35" stop-color="#f2b53a" stop-opacity="0.22" />
                        <stop offset="1" stop-color="#f2b53a" stop-opacity="0" />
                    </radialGradient>
                </defs>
                <rect width={WIDTH} height={HEIGHT} fill={BG} />
                {layers}
            </svg>
        )
    }
}
