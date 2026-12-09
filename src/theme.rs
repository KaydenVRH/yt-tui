//! The fourteen looks, shared with kshell:
//!
//! - **Neon** — a cyberpunk city on tape: hot magenta and electric cyan with
//!   sunset yellow, tags that lean forward (◢ … ◤), panels with cut corners and
//!   `▸▸` readout titles, a synthwave sun on the empty screens. Or kshell's
//!   Violet: electric violet and orchid, the sunset yellow kept.
//! - **Stark** — a HUD: ice-blue light and Iron Man red, heavy corner brackets,
//!   `[ READOUT ]` titles and `[KEY]` tags, an arc reactor on the empty screens.
//! - **Arcane** — magic: violet into rose with a spectral spark, rounded panels
//!   with `✦` titles, glowing runestone tags, a magic circle among the stars.
//!   It comes in kshell's colourways too: Bloodmoon, Verdant and Moonsteel.
//! - **Eclipse** — totality: the sun's gold and moonlight silver on midnight,
//!   `☾` titles in tracked capitals, `⟨ TAGS ⟩` like a star chart, an eclipse
//!   with its diamond ring on the empty screens.
//! - **Abyss** — the deep sea: bioluminescent teal and jellyfish violet, `≋`
//!   titles, tags in glowing pods, a jellyfish over the sea floor.
//! - **Forge** — a smithy at night: molten orange and white-gold on soot,
//!   heavy riveted panels, tags stamped into plates, an anvil throwing sparks.
//! - **Frost** — the polar night: glacier blue, the aurora's green and pink,
//!   panels with faceted corners, `❄` titles, the aurora over icy peaks.
//! - **Phosphor** — a green-screen terminal: P1 green and amber, `+--+`
//!   panels, `> prompt` titles, tags in inverse video, a monitor. Or kshell's
//!   Ultraviolet: hot pink and violet on a violet-black tube.
//! - **Sakura** — a garden at dusk: petal pink, lantern gold, wisteria,
//!   `❀` titles, a moonlit branch over a pond.
//! - **Tempest** — a thunderstorm: storm blue, the flash and bolt yellow,
//!   double-lined panels charged with `ϟ`, a storm at sea.
//! - **Obsidian** — volcanic glass: a violet-grey sheen and cold white glints
//!   on near-pure black, one ember orange, panels chipped at two corners,
//!   shard tags, a knapped arrowhead over ember-lit cracks.
//! - **Solitude** — the quiet one: flat slate, square hairline panels with one
//!   corner folded back, lowercase titles with a bone-white caret, the Milky
//!   Way over a lone figure holding a star, drawn in ink on old paper.
//! - **Dusk** — the evening seen from orbit: lavender running into peach on
//!   a plum-indigo night, rounded panels with a star and a two-colour dash
//!   before the title, soft pill tags, `✧` stars for marks, a ringed planet
//!   among the stars.
//! - **Chameleon** — kshell's theme with no colours of its own: Solitude's
//!   quiet look in whatever the wallpaper's colours are, read from the
//!   palette kshell writes (`~/.config/kshell/chameleon.json`) and read again
//!   whenever it changes.
//!
//! By default the look follows whichever of the fourteen kshell is wearing (its
//! `[theme] name`), live; `theme = …` in the config, `--theme` or `t` pick one.
//! True colour throughout; the background is left to the terminal.

use ratatui::{
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Borders},
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Neon(Sign),
    Stark,
    Arcane(Colourway),
    Eclipse,
    Abyss,
    Forge,
    Frost,
    Phosphor(Tube),
    Sakura,
    Tempest,
    Obsidian,
    Solitude,
    Dusk,
    /// kshell's Chameleon: Solitude's quiet look in the wallpaper's own
    /// colours, read from the palette kshell writes (and re-read when it does).
    Chameleon,
}

impl Theme {
    pub const ALL: [Theme; 14] = [
        Theme::Neon(Sign::Magenta), Theme::Stark, Theme::Arcane(Colourway::Amethyst), Theme::Eclipse, Theme::Abyss,
        Theme::Forge, Theme::Frost, Theme::Phosphor(Tube::Green), Theme::Sakura, Theme::Tempest,
        Theme::Obsidian, Theme::Solitude, Theme::Dusk, Theme::Chameleon,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Neon(Sign::Magenta) => "Neon",
            Theme::Neon(Sign::Violet) => "Neon Violet",
            Theme::Stark => "Stark",
            Theme::Arcane(Colourway::Amethyst) => "Arcane",
            Theme::Arcane(Colourway::Bloodmoon) => "Arcane Bloodmoon",
            Theme::Arcane(Colourway::Verdant) => "Arcane Verdant",
            Theme::Arcane(Colourway::Moonsteel) => "Arcane Moonsteel",
            Theme::Eclipse => "Eclipse",
            Theme::Abyss => "Abyss",
            Theme::Forge => "Forge",
            Theme::Frost => "Frost",
            Theme::Phosphor(Tube::Green) => "Phosphor",
            Theme::Phosphor(Tube::Ultraviolet) => "Phosphor Ultraviolet",
            Theme::Sakura => "Sakura",
            Theme::Tempest => "Tempest",
            Theme::Obsidian => "Obsidian",
            Theme::Solitude => "Solitude",
            Theme::Dusk => "Dusk",
            Theme::Chameleon => "Chameleon",
        }
    }

    /// A theme by name, as kshell or a person would write it.
    pub fn parse(name: &str) -> Option<Theme> {
        match name.trim().to_lowercase().replace(['-', '_'], " ").as_str() {
            "neon" | "cyberpunk" | "synthwave" => Some(Theme::Neon(Sign::Magenta)),
            "neon violet" => Some(Theme::Neon(Sign::Violet)),
            "stark" | "hud" | "jarvis" => Some(Theme::Stark),
            "arcane" | "magic" => Some(Theme::Arcane(Colourway::Amethyst)),
            "arcane bloodmoon" | "bloodmoon" => Some(Theme::Arcane(Colourway::Bloodmoon)),
            "arcane verdant" | "verdant" => Some(Theme::Arcane(Colourway::Verdant)),
            "arcane moonsteel" | "moonsteel" => Some(Theme::Arcane(Colourway::Moonsteel)),
            // and its other skies
            "eclipse" | "totality" | "celestial" | "eclipse blood moon" | "eclipse ring of fire" | "eclipse aurora"
            | "eclipse binary" | "eclipse corona" => Some(Theme::Eclipse),
            "abyss" | "deep" | "deep sea" => Some(Theme::Abyss),
            "forge" | "smithy" => Some(Theme::Forge),
            "frost" | "polar" | "aurora" => Some(Theme::Frost),
            "phosphor" | "crt" | "green screen" => Some(Theme::Phosphor(Tube::Green)),
            "phosphor ultraviolet" | "ultraviolet" => Some(Theme::Phosphor(Tube::Ultraviolet)),
            "sakura" | "blossom" => Some(Theme::Sakura),
            "tempest" | "storm" => Some(Theme::Tempest),
            "obsidian" | "volcanic glass" => Some(Theme::Obsidian),
            "solitude" | "slate" => Some(Theme::Solitude),
            // its variants are other skies, the same look
            "dusk" | "evening" | "dusk orbit" | "dusk nebula" | "dusk rings" | "dusk lake" => Some(Theme::Dusk),
            "chameleon" | "wallpaper" => Some(Theme::Chameleon),
            _ => None,
        }
    }

    pub fn next(self) -> Theme {
        Self::ALL[(self.index() as usize + 1) % Self::ALL.len()]
    }

    fn index(self) -> u8 {
        let kind = std::mem::discriminant(&self);
        Self::ALL.iter().position(|t| std::mem::discriminant(t) == kind).unwrap_or(0) as u8
    }
}

/// Arcane's colours: its own violet and rose, or one of kshell's variants of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colourway {
    Amethyst,
    Bloodmoon,
    Verdant,
    Moonsteel,
}

impl Colourway {
    const ALL: [Colourway; 4] = [Colourway::Amethyst, Colourway::Bloodmoon, Colourway::Verdant, Colourway::Moonsteel];
}

/// Neon's colours: its own magenta and cyan, or kshell's Violet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Magenta,
    Violet,
}

impl Sign {
    const ALL: [Sign; 2] = [Sign::Magenta, Sign::Violet];
}

/// Phosphor's colours: P1 green, or kshell's Ultraviolet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tube {
    Green,
    Ultraviolet,
}

impl Tube {
    const ALL: [Tube; 2] = [Tube::Green, Tube::Ultraviolet];
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The look in the low four bits, its colourway (Arcane's, Phosphor's or Neon's)
/// above them.
pub fn current() -> Theme {
    let v = CURRENT.load(Ordering::Relaxed) as usize;
    match Theme::ALL[(v & 15) % Theme::ALL.len()] {
        Theme::Arcane(_) => Theme::Arcane(Colourway::ALL[(v >> 4) % Colourway::ALL.len()]),
        Theme::Phosphor(_) => Theme::Phosphor(Tube::ALL[(v >> 4) % Tube::ALL.len()]),
        Theme::Neon(_) => Theme::Neon(Sign::ALL[(v >> 4) % Sign::ALL.len()]),
        theme => theme,
    }
}

pub fn set(theme: Theme) {
    let colourway = match theme {
        Theme::Arcane(c) => Colourway::ALL.iter().position(|&w| w == c).unwrap_or(0) as u8,
        Theme::Phosphor(c) => Tube::ALL.iter().position(|&w| w == c).unwrap_or(0) as u8,
        Theme::Neon(c) => Sign::ALL.iter().position(|&w| w == c).unwrap_or(0) as u8,
        _ => 0,
    };
    CURRENT.store(theme.index() | colourway << 4, Ordering::Relaxed);
}

// MARK: - following kshell

/// Keeps the look in step with kshell's theme while it's on `auto`: checks
/// kshell's config when it changes (a stat a second, nothing more).
pub struct Follower {
    path: Option<PathBuf>,
    seen: Option<SystemTime>,
    pub auto: bool,
}

impl Follower {
    pub fn new(auto: bool) -> Self {
        let path = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/kshell/config.toml"));
        let mut follower = Follower { path, seen: None, auto };
        follower.poll();
        follower
    }

    /// Re-read kshell's theme if its config has changed. True when the look did.
    pub fn poll(&mut self) -> bool {
        if !self.auto {
            return false;
        }
        let Some(path) = &self.path else { return false };
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if modified.is_none() || modified == self.seen {
            return false;
        }
        self.seen = modified;
        let Some(theme) = std::fs::read_to_string(path).ok().and_then(|text| kshell_theme(&text)) else {
            return false;
        };
        let mut changed = theme != current();
        if theme == Theme::Chameleon {
            // the wallpaper changed under it: same look, new colours
            reload_chameleon();
            changed = true;
        }
        set(theme);
        changed
    }
}

/// The trademark theme named in a kshell config's `[theme]` section, if any.
pub fn kshell_theme(config: &str) -> Option<Theme> {
    let mut in_theme = false;
    for line in config.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') {
            in_theme = line == "[theme]";
            continue;
        }
        if !in_theme {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == "name" {
                return Theme::parse(value.trim().trim_matches('"'));
            }
        }
    }
    None
}

// MARK: - Chameleon's colours

/// The wallpaper's palette as kshell last wrote it, `None` until read.
static CHAMELEON: std::sync::RwLock<Option<Palette>> = std::sync::RwLock::new(None);

/// Read `~/.config/kshell/chameleon.json` again (kshell rewrote it).
pub fn reload_chameleon() {
    let read = || -> Option<Palette> {
        let home = std::env::var_os("HOME")?;
        let text = std::fs::read_to_string(PathBuf::from(home).join(".config/kshell/chameleon.json")).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        let p = json.get("palette")?;
        let colour = |key: &str| -> Option<Color> {
            let hex = p.get(key)?.as_str()?.trim_start_matches('#');
            let v = u32::from_str_radix(hex.get(..6)?, 16).ok()?;
            Some(Color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
        };
        Some(Palette {
            accent: colour("accent")?,
            highlight: colour("highlight")?,
            mid: colour("mid")?,
            text: colour("text")?,
            dim: colour("dim")?,
            faint: colour("bg_light")?,
            selected: colour("selection")?,
            ink: colour("bg")?,
        })
    };
    if let Ok(mut slot) = CHAMELEON.write() {
        *slot = read();
    }
}

fn chameleon_palette() -> Palette {
    if CHAMELEON.read().map(|p| p.is_none()).unwrap_or(true) {
        reload_chameleon();
    }
    CHAMELEON.read().ok().and_then(|p| *p).unwrap_or(Palette {
        // until kshell has written one: Dusk's
        accent: Color::Rgb(179, 157, 242),
        highlight: Color::Rgb(244, 174, 138),
        mid: Color::Rgb(229, 143, 182),
        text: Color::Rgb(228, 220, 243),
        dim: Color::Rgb(138, 128, 166),
        faint: Color::Rgb(52, 43, 87),
        selected: Color::Rgb(52, 43, 87),
        ink: Color::Rgb(22, 18, 42),
    })
}

// MARK: - colours

#[derive(Clone, Copy)]
struct Palette {
    accent: Color,
    highlight: Color,
    mid: Color,
    text: Color,
    dim: Color,
    faint: Color,
    selected: Color,
    ink: Color,
}

fn palette() -> Palette {
    match current() {
        Theme::Neon(Sign::Violet) => Palette {
            accent: Color::Rgb(168, 58, 255),
            highlight: Color::Rgb(228, 121, 255),
            mid: Color::Rgb(255, 210, 63),
            text: Color::Rgb(241, 228, 255),
            dim: Color::Rgb(128, 96, 168),
            faint: Color::Rgb(70, 38, 108),
            selected: Color::Rgb(56, 14, 100),
            ink: Color::Rgb(13, 3, 32),
        },
        Theme::Neon(Sign::Magenta) => Palette {
            accent: Color::Rgb(255, 46, 151),
            highlight: Color::Rgb(0, 240, 255),
            mid: Color::Rgb(255, 210, 63),
            text: Color::Rgb(245, 230, 255),
            dim: Color::Rgb(122, 92, 153),
            faint: Color::Rgb(66, 40, 96),
            selected: Color::Rgb(52, 16, 74),
            ink: Color::Rgb(11, 4, 24),
        },
        Theme::Stark => Palette {
            accent: Color::Rgb(55, 216, 255),
            highlight: Color::Rgb(230, 246, 255),
            // Iron Man red-gold for the warm notes
            mid: Color::Rgb(255, 190, 70),
            text: Color::Rgb(207, 233, 247),
            dim: Color::Rgb(84, 122, 141),
            faint: Color::Rgb(30, 58, 72),
            selected: Color::Rgb(8, 42, 58),
            ink: Color::Rgb(2, 12, 18),
        },
        Theme::Arcane(Colourway::Amethyst) => Palette {
            accent: Color::Rgb(181, 108, 255),
            highlight: Color::Rgb(255, 122, 217),
            mid: Color::Rgb(125, 240, 255),
            text: Color::Rgb(236, 223, 255),
            dim: Color::Rgb(125, 106, 158),
            faint: Color::Rgb(62, 44, 92),
            selected: Color::Rgb(44, 22, 70),
            ink: Color::Rgb(14, 6, 26),
        },
        // kshell's Arcane variants: the same colours as their kitty and nvim themes
        Theme::Arcane(Colourway::Bloodmoon) => Palette {
            accent: Color::Rgb(255, 79, 110),
            highlight: Color::Rgb(255, 184, 107),
            mid: Color::Rgb(185, 140, 255),
            text: Color::Rgb(255, 227, 232),
            dim: Color::Rgb(158, 106, 120),
            faint: Color::Rgb(87, 43, 58),
            selected: Color::Rgb(69, 20, 42),
            ink: Color::Rgb(22, 6, 11),
        },
        Theme::Arcane(Colourway::Verdant) => Palette {
            accent: Color::Rgb(63, 224, 160),
            highlight: Color::Rgb(245, 199, 107),
            mid: Color::Rgb(255, 159, 207),
            text: Color::Rgb(221, 251, 238),
            dim: Color::Rgb(95, 138, 120),
            faint: Color::Rgb(43, 87, 69),
            selected: Color::Rgb(20, 58, 43),
            ink: Color::Rgb(5, 18, 13),
        },
        Theme::Arcane(Colourway::Moonsteel) => Palette {
            accent: Color::Rgb(111, 159, 216),
            highlight: Color::Rgb(217, 185, 140),
            mid: Color::Rgb(156, 207, 159),
            text: Color::Rgb(225, 231, 238),
            dim: Color::Rgb(102, 116, 138),
            faint: Color::Rgb(53, 64, 80),
            selected: Color::Rgb(31, 42, 56),
            ink: Color::Rgb(10, 13, 18),
        },
        Theme::Eclipse => Palette {
            accent: Color::Rgb(233, 196, 106),
            highlight: Color::Rgb(200, 211, 245),
            // the corona's ember
            mid: Color::Rgb(255, 158, 94),
            text: Color::Rgb(230, 233, 245),
            dim: Color::Rgb(106, 113, 147),
            faint: Color::Rgb(40, 46, 74),
            selected: Color::Rgb(24, 30, 58),
            ink: Color::Rgb(7, 10, 24),
        },
        Theme::Abyss => Palette {
            accent: Color::Rgb(46, 230, 214),
            highlight: Color::Rgb(140, 123, 255),
            // plankton green
            mid: Color::Rgb(92, 255, 184),
            text: Color::Rgb(210, 244, 241),
            dim: Color::Rgb(63, 110, 122),
            faint: Color::Rgb(20, 52, 64),
            selected: Color::Rgb(6, 40, 52),
            ink: Color::Rgb(2, 12, 20),
        },
        Theme::Forge => Palette {
            accent: Color::Rgb(255, 122, 26),
            highlight: Color::Rgb(255, 210, 122),
            // ember red
            mid: Color::Rgb(255, 59, 47),
            text: Color::Rgb(246, 231, 216),
            dim: Color::Rgb(125, 97, 82),
            faint: Color::Rgb(62, 40, 28),
            selected: Color::Rgb(58, 36, 20),
            ink: Color::Rgb(20, 13, 9),
        },
        Theme::Frost => Palette {
            accent: Color::Rgb(166, 225, 255),
            highlight: Color::Rgb(116, 247, 181),
            // the aurora's pink fringe
            mid: Color::Rgb(255, 121, 198),
            text: Color::Rgb(230, 244, 255),
            dim: Color::Rgb(90, 117, 144),
            faint: Color::Rgb(30, 48, 70),
            selected: Color::Rgb(28, 53, 80),
            ink: Color::Rgb(7, 16, 27),
        },
        Theme::Phosphor(Tube::Ultraviolet) => Palette {
            accent: Color::Rgb(255, 79, 216),
            highlight: Color::Rgb(255, 208, 244),
            // the ultraviolet lamp
            mid: Color::Rgb(160, 112, 255),
            text: Color::Rgb(245, 198, 236),
            dim: Color::Rgb(107, 46, 99),
            faint: Color::Rgb(42, 15, 38),
            selected: Color::Rgb(58, 15, 52),
            ink: Color::Rgb(10, 2, 9),
        },
        Theme::Phosphor(Tube::Green) => Palette {
            accent: Color::Rgb(57, 255, 122),
            highlight: Color::Rgb(200, 255, 216),
            // the warning lamp
            mid: Color::Rgb(255, 176, 0),
            text: Color::Rgb(180, 245, 198),
            dim: Color::Rgb(46, 107, 68),
            faint: Color::Rgb(15, 42, 24),
            selected: Color::Rgb(15, 58, 30),
            ink: Color::Rgb(2, 10, 5),
        },
        Theme::Sakura => Palette {
            accent: Color::Rgb(255, 143, 184),
            highlight: Color::Rgb(255, 203, 122),
            // wisteria
            mid: Color::Rgb(169, 139, 255),
            text: Color::Rgb(251, 239, 244),
            dim: Color::Rgb(140, 107, 128),
            faint: Color::Rgb(58, 34, 50),
            selected: Color::Rgb(58, 31, 48),
            ink: Color::Rgb(21, 11, 18),
        },
        Theme::Tempest => Palette {
            accent: Color::Rgb(143, 163, 255),
            highlight: Color::Rgb(230, 235, 255),
            // bolt yellow
            mid: Color::Rgb(255, 228, 92),
            text: Color::Rgb(225, 232, 245),
            dim: Color::Rgb(86, 97, 122),
            faint: Color::Rgb(32, 38, 58),
            selected: Color::Rgb(35, 43, 72),
            ink: Color::Rgb(8, 10, 17),
        },
        Theme::Obsidian => Palette {
            accent: Color::Rgb(171, 163, 201),
            highlight: Color::Rgb(241, 243, 250),
            // the one ember
            mid: Color::Rgb(255, 106, 43),
            text: Color::Rgb(222, 220, 230),
            dim: Color::Rgb(94, 90, 110),
            faint: Color::Rgb(38, 36, 46),
            selected: Color::Rgb(38, 35, 47),
            ink: Color::Rgb(5, 5, 6),
        },
        Theme::Solitude => Palette {
            accent: Color::Rgb(168, 173, 176),
            // the one warm colour: bone white, like the paper of its
            // wallpaper's ink drawing
            highlight: Color::Rgb(217, 204, 175),
            mid: Color::Rgb(191, 179, 154),
            text: Color::Rgb(202, 204, 204),
            dim: Color::Rgb(121, 129, 134),
            faint: Color::Rgb(44, 51, 55),
            selected: Color::Rgb(52, 61, 65),
            ink: Color::Rgb(16, 19, 21),
        },
        Theme::Chameleon => chameleon_palette(),
        Theme::Dusk => Palette {
            // lavender running into peach
            accent: Color::Rgb(179, 157, 242),
            highlight: Color::Rgb(244, 174, 138),
            // rose
            mid: Color::Rgb(229, 143, 182),
            text: Color::Rgb(228, 220, 243),
            dim: Color::Rgb(138, 128, 166),
            faint: Color::Rgb(52, 43, 87),
            selected: Color::Rgb(52, 43, 87),
            ink: Color::Rgb(22, 18, 42),
        },
    }
}

/// The main colour: magenta, ice blue, violet, gold, teal, molten orange,
/// glacier blue, phosphor green, petal pink, storm blue, obsidian's sheen,
/// slate.
pub fn accent() -> Color {
    palette().accent
}
/// The second colour: cyan, white light, rose, moonlight, jellyfish violet.
pub fn highlight() -> Color {
    palette().highlight
}
/// The warm note: sunset yellow, Iron Man gold, spectral cyan, corona ember,
/// plankton green.
pub fn mid() -> Color {
    palette().mid
}
pub fn text() -> Color {
    palette().text
}
pub fn dim() -> Color {
    palette().dim
}
pub fn faint() -> Color {
    palette().faint
}
pub fn selected() -> Color {
    palette().selected
}
/// What sits on a filled tag: near-black.
pub fn ink() -> Color {
    palette().ink
}

// MARK: - glyphs

/// What leads a secondary line (a channel, a readout).
pub fn mark() -> &'static str {
    match current() {
        Theme::Neon(_) => "▸▸",
        Theme::Stark => "//",
        Theme::Arcane(_) => "✦",
        Theme::Eclipse => "☾",
        Theme::Abyss => "≋",
        Theme::Forge => "▰▰",
        Theme::Frost => "❄",
        Theme::Phosphor(_) => ">_",
        Theme::Sakura => "❀",
        Theme::Tempest => "ϟ",
        Theme::Obsidian => "◆",
        Theme::Solitude | Theme::Chameleon => "—",
        Theme::Dusk => "✧",
    }
}

/// The armed row's markers: a bar at the edge and a pointer.
pub fn cursor() -> (&'static str, &'static str) {
    match current() {
        Theme::Neon(_) => ("▌", "▸"),
        Theme::Stark => ("┃", "▶"),
        Theme::Arcane(_) => ("│", "✦"),
        Theme::Eclipse => ("│", "☾"),
        Theme::Abyss => ("│", "◉"),
        Theme::Forge => ("▐", "▶"),
        Theme::Frost => ("│", "❄"),
        Theme::Phosphor(_) => ("█", ">"),
        Theme::Sakura => ("│", "❀"),
        Theme::Tempest => ("┃", "ϟ"),
        Theme::Obsidian => ("▏", "◆"),
        Theme::Solitude | Theme::Chameleon => ("▎", "›"),
        Theme::Dusk => ("▏", "✧"),
    }
}

/// The progress bar: filled, head, empty.
pub fn track() -> (&'static str, &'static str, &'static str) {
    match current() {
        Theme::Neon(_) => ("━", "◆", "─"),
        Theme::Stark => ("━", "▮", "╌"),
        Theme::Arcane(_) => ("━", "✦", "┄"),
        Theme::Eclipse => ("━", "◐", "┈"),
        Theme::Abyss => ("━", "◉", "∙"),
        Theme::Forge => ("━", "✶", "─"),
        Theme::Frost => ("━", "❄", "┈"),
        Theme::Phosphor(_) => ("█", "▌", "░"),
        Theme::Sakura => ("━", "❀", "┄"),
        Theme::Tempest => ("━", "ϟ", "╌"),
        Theme::Obsidian => ("━", "✦", "┈"),
        Theme::Solitude | Theme::Chameleon => ("━", "▎", "─"),
        Theme::Dusk => ("━", "✧", "⋅"),
    }
}

// MARK: - pieces

/// A panel's corners cut off, the way a city sign would be.
const CUT: border::Set = border::Set {
    top_left: "╱",
    top_right: "╲",
    bottom_left: "╲",
    bottom_right: "╱",
    vertical_left: "│",
    vertical_right: "│",
    horizontal_top: "─",
    horizontal_bottom: "─",
};

/// Heavy corners on fine lines: a HUD's targeting brackets.
const BRACKETS: border::Set = border::Set {
    top_left: "┏",
    top_right: "┓",
    bottom_left: "┗",
    bottom_right: "┛",
    vertical_left: "╎",
    vertical_right: "╎",
    horizontal_top: "─",
    horizontal_bottom: "─",
};

/// A gem's corners on fine lines, for Frost.
const FACETS: border::Set = border::Set {
    top_left: "◆",
    top_right: "◆",
    bottom_left: "◆",
    bottom_right: "◆",
    vertical_left: "│",
    vertical_right: "│",
    horizontal_top: "─",
    horizontal_bottom: "─",
};

/// Fine lines with two corners chipped off, the way a flake leaves glass,
/// for Obsidian.
const CHIPPED: border::Set = border::Set {
    top_left: "◢",
    top_right: "╮",
    bottom_left: "╰",
    bottom_right: "◤",
    vertical_left: "│",
    vertical_right: "│",
    horizontal_top: "─",
    horizontal_bottom: "─",
};

/// Square hairlines with the top corner folded back, for Solitude.
const FOLDED: border::Set = border::Set {
    top_left: "╱",
    top_right: "┐",
    bottom_left: "└",
    bottom_right: "┘",
    vertical_left: "│",
    vertical_right: "│",
    horizontal_top: "─",
    horizontal_bottom: "─",
};

/// A terminal's own box drawing, for Phosphor.
const ASCII: border::Set = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

/// A panel in the current look: lit when it has the keyboard, faint otherwise.
pub fn panel(title: impl Into<String>, focused: bool) -> Block<'static> {
    let title = title.into();
    let p = palette();
    let edge = Style::new().fg(if focused { p.accent } else { p.faint });
    let (set, spans) = match current() {
        Theme::Neon(_) => (
            CUT,
            vec![
                Span::raw(" "),
                Span::styled("▸▸ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.highlight } else { p.dim }).bold()),
                Span::raw(" "),
            ],
        ),
        Theme::Stark => (
            BRACKETS,
            vec![
                Span::styled(" [ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.highlight } else { p.dim }).bold()),
                Span::styled(" ] ", Style::new().fg(if focused { p.accent } else { p.dim })),
            ],
        ),
        Theme::Arcane(_) => (
            border::ROUNDED,
            vec![
                Span::styled(" ✦ ", Style::new().fg(if focused { p.highlight } else { p.dim })),
                Span::styled(title.trim().to_string(), Style::new().fg(if focused { p.text } else { p.dim }).italic().bold()),
                Span::styled(" ✦ ", Style::new().fg(if focused { p.accent } else { p.dim })),
            ],
        ),
        Theme::Eclipse => (
            border::ROUNDED,
            vec![
                Span::styled(" ☾ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.highlight } else { p.dim }).bold()),
                Span::styled(" ✧ ", Style::new().fg(if focused { p.accent } else { p.dim })),
            ],
        ),
        Theme::Abyss => (
            border::ROUNDED,
            vec![
                Span::styled(" ≋ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_string(), Style::new().fg(if focused { p.text } else { p.dim }).bold()),
                Span::styled(" ∘ ", Style::new().fg(if focused { p.highlight } else { p.dim })),
            ],
        ),
        Theme::Forge => (
            border::THICK,
            vec![
                Span::styled(" ▰ ", Style::new().fg(if focused { p.mid } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.highlight } else { p.dim }).bold()),
                Span::styled(" ▰ ", Style::new().fg(if focused { p.accent } else { p.dim })),
            ],
        ),
        Theme::Frost => (
            FACETS,
            vec![
                Span::styled(" ❄ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_string(), Style::new().fg(if focused { p.text } else { p.dim })),
                Span::styled(" ❅ ", Style::new().fg(if focused { p.highlight } else { p.dim })),
            ],
        ),
        Theme::Phosphor(_) => (
            ASCII,
            vec![
                Span::styled(" > ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.accent } else { p.dim }).bold()),
                Span::styled(if focused { "█ " } else { "  " }, Style::new().fg(p.accent)),
            ],
        ),
        Theme::Sakura => (
            border::ROUNDED,
            vec![
                Span::styled(" ❀ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(title.trim().to_string(), Style::new().fg(if focused { p.text } else { p.dim }).italic()),
                Span::styled(" ✿ ", Style::new().fg(if focused { p.highlight } else { p.dim })),
            ],
        ),
        Theme::Tempest => (
            border::DOUBLE,
            vec![
                Span::styled(" ϟ ", Style::new().fg(if focused { p.mid } else { p.dim })),
                Span::styled(title.trim().to_uppercase(), Style::new().fg(if focused { p.highlight } else { p.dim }).bold().italic()),
                Span::styled(" ϟ ", Style::new().fg(if focused { p.mid } else { p.dim })),
            ],
        ),
        Theme::Obsidian => (
            CHIPPED,
            vec![
                Span::styled(" ◆ ", Style::new().fg(if focused { p.accent } else { p.dim })),
                Span::styled(spaced(&title.trim().to_uppercase()), Style::new().fg(if focused { p.highlight } else { p.dim })),
                Span::styled(if focused { " ✦ " } else { "   " }, Style::new().fg(p.highlight)),
            ],
        ),
        Theme::Solitude | Theme::Chameleon => (
            FOLDED,
            vec![
                Span::raw(" "),
                Span::styled(title.trim().to_lowercase(), Style::new().fg(if focused { p.text } else { p.dim })),
                Span::styled(if focused { "_ " } else { "  " }, Style::new().fg(p.highlight).bold()),
            ],
        ),
        Theme::Dusk => {
            // a star, the two colours meeting in a short dash, then the title
            let (a, b) = if focused { (p.accent, p.highlight) } else { (p.faint, p.faint) };
            let mut spans = vec![
                Span::raw(" "),
                Span::styled("✧ ", Style::new().fg(if focused { p.text } else { p.faint })),
            ];
            spans.extend(gradient("━━", a, b, Style::new()));
            spans.push(Span::styled(format!(" {} ", title.trim()), Style::new().fg(if focused { p.text } else { p.dim }).bold()));
            (border::ROUNDED, spans)
        }
    };
    let mut block = Block::new().borders(Borders::ALL).border_set(set).border_style(edge);
    if !title.trim().is_empty() {
        block = block.title(Line::from(spans));
    }
    block
}

/// A tag: `◢ TEXT ◤` leaning forward, `[TEXT]` on a HUD, a glowing runestone
/// with round ends, `⟨ TEXT ⟩` like a label on a star chart, or a glowing pod.
pub fn tag(text: impl Into<String>, colour: Color) -> Vec<Span<'static>> {
    let text = text.into();
    match current() {
        Theme::Neon(_) => vec![
            Span::styled("◢", Style::new().fg(colour)),
            Span::styled(text, Style::new().fg(ink()).bg(colour).bold()),
            Span::styled("◤", Style::new().fg(colour)),
        ],
        Theme::Stark => vec![
            Span::styled("[", Style::new().fg(colour)),
            Span::styled(text.trim().to_uppercase(), Style::new().fg(colour).bold()),
            Span::styled("]", Style::new().fg(colour)),
        ],
        Theme::Arcane(_) => vec![
            Span::styled("\u{e0b6}", Style::new().fg(colour)),
            Span::styled(text, Style::new().fg(ink()).bg(colour).bold()),
            Span::styled("\u{e0b4}", Style::new().fg(colour)),
        ],
        Theme::Eclipse => vec![
            Span::styled("⟨", Style::new().fg(colour)),
            Span::styled(text.trim().to_uppercase(), Style::new().fg(colour).bold()),
            Span::styled("⟩", Style::new().fg(colour)),
        ],
        Theme::Abyss => vec![
            Span::styled("◖", Style::new().fg(colour)),
            Span::styled(text, Style::new().fg(ink()).bg(colour).bold()),
            Span::styled("◗", Style::new().fg(colour)),
        ],
        Theme::Forge => vec![
            Span::styled("▐", Style::new().fg(colour)),
            Span::styled(text.trim().to_uppercase(), Style::new().fg(ink()).bg(colour).bold()),
            Span::styled("▌", Style::new().fg(colour)),
        ],
        Theme::Frost => vec![
            Span::styled("◇", Style::new().fg(colour)),
            Span::styled(text, Style::new().fg(colour).bold()),
            Span::styled("◇", Style::new().fg(colour)),
        ],
        Theme::Phosphor(_) => vec![
            Span::styled(format!(" {} ", text.trim().to_uppercase()), Style::new().fg(ink()).bg(colour).bold()),
        ],
        Theme::Sakura => vec![
            Span::styled("❀", Style::new().fg(colour)),
            Span::styled(text, Style::new().fg(colour).bold()),
        ],
        Theme::Tempest => vec![
            Span::styled("⟦", Style::new().fg(colour)),
            Span::styled(text.trim().to_uppercase(), Style::new().fg(colour).bold().italic()),
            Span::styled("⟧", Style::new().fg(colour)),
        ],
        Theme::Obsidian => vec![
            Span::styled("◣", Style::new().fg(colour)),
            Span::styled(text.trim().to_uppercase(), Style::new().fg(colour).bold()),
            Span::styled("◥", Style::new().fg(colour)),
        ],
        Theme::Solitude | Theme::Chameleon => vec![
            Span::styled("▎", Style::new().fg(colour)),
            Span::styled(text.trim().to_lowercase(), Style::new().fg(colour)),
        ],
        // a soft pill: the colour washed over the ground, the text in it
        Theme::Dusk => {
            let wash = mix(colour, ink(), 0.72);
            vec![
                Span::styled("\u{e0b6}", Style::new().fg(wash)),
                Span::styled(text, Style::new().fg(colour).bg(wash)),
                Span::styled("\u{e0b4}", Style::new().fg(wash)),
            ]
        }
    }
}

/// Capitals tracked out, the way Obsidian letters its titles.
fn spaced(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for (i, c) in text.chars().enumerate() {
        if i > 0 && c != ' ' {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Text running from one colour to another, character by character.
pub fn gradient(text: &str, from: Color, to: Color, style: Style) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len().max(2) - 1;
    chars
        .iter()
        .enumerate()
        .map(|(i, c)| Span::styled(c.to_string(), style.fg(mix(from, to, i as f64 / n as f64))))
        .collect()
}

/// A colour part-way between two RGB colours.
pub fn mix(a: Color, b: Color, t: f64) -> Color {
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
            let l = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t.clamp(0.0, 1.0)).round() as u8;
            Color::Rgb(l(r1, r2), l(g1, g2), l(b1, b2))
        }
        _ => a,
    }
}

/// The yt-tui logo in the current look.
pub fn logo() -> Vec<Span<'static>> {
    let p = palette();
    match current() {
        Theme::Neon(_) => {
            let mut spans = tag(" ▶ ", p.accent);
            spans.push(Span::raw(" "));
            spans.extend(gradient("YT//TUI", p.accent, p.highlight, Style::new().bold().italic()));
            spans
        }
        Theme::Stark => {
            let mut spans = vec![Span::styled("◉ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("Y T · T U I", p.highlight, p.accent, Style::new().bold()));
            spans.push(Span::styled("  // MK-II", Style::new().fg(p.dim)));
            spans
        }
        Theme::Arcane(_) => {
            let mut spans = vec![Span::styled("✦ ", Style::new().fg(p.highlight).bold())];
            spans.extend(gradient("yt·tui", p.accent, p.highlight, Style::new().bold().italic()));
            spans.push(Span::styled(" ✧", Style::new().fg(p.mid)));
            spans
        }
        Theme::Eclipse => {
            let mut spans = vec![Span::styled("◐ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("Y T · T U I", p.accent, p.highlight, Style::new().bold()));
            spans.push(Span::styled("  ☾ ✧", Style::new().fg(p.dim)));
            spans
        }
        Theme::Abyss => {
            let mut spans = vec![Span::styled("≋ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("yt-tui", p.accent, p.highlight, Style::new().bold()));
            spans.push(Span::styled(" ∘ °", Style::new().fg(p.mid)));
            spans
        }
        Theme::Forge => {
            let mut spans = tag(" ▲ ", p.accent);
            spans.push(Span::raw(" "));
            spans.extend(gradient("YT-TUI", p.highlight, p.mid, Style::new().bold()));
            spans.push(Span::styled("  ✶ ·", Style::new().fg(p.highlight)));
            spans
        }
        Theme::Frost => {
            let mut spans = vec![Span::styled("❄ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("y t · t u i", Color::Rgb(255, 255, 255), p.accent, Style::new()));
            spans.push(Span::styled("  ❅ ·", Style::new().fg(p.highlight)));
            spans
        }
        Theme::Phosphor(_) => vec![
            Span::styled("> ", Style::new().fg(p.accent).bold()),
            Span::styled("YT-TUI", Style::new().fg(p.accent).bold()),
            Span::styled("█", Style::new().fg(p.accent)),
            Span::styled("  READY.", Style::new().fg(p.dim)),
        ],
        Theme::Sakura => {
            let mut spans = vec![Span::styled("❀ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("yt-tui", p.accent, p.highlight, Style::new().italic()));
            spans.push(Span::styled(" ✿ ·", Style::new().fg(p.mid)));
            spans
        }
        Theme::Tempest => {
            let mut spans = vec![Span::styled("ϟ ", Style::new().fg(p.mid).bold())];
            spans.extend(gradient("YT//TUI", p.highlight, p.accent, Style::new().bold().italic()));
            spans.push(Span::styled("  ╱╲╱", Style::new().fg(p.dim)));
            spans
        }
        Theme::Obsidian => {
            let mut spans = vec![Span::styled("◆ ", Style::new().fg(p.accent).bold())];
            spans.extend(gradient("Y T · T U I", p.highlight, p.accent, Style::new()));
            spans.push(Span::styled("  ◢◤", Style::new().fg(p.dim)));
            spans.push(Span::styled(" ·", Style::new().fg(p.mid)));
            spans
        }
        Theme::Solitude | Theme::Chameleon => vec![
            Span::styled("▎", Style::new().fg(p.highlight)),
            Span::styled("yt-tui", Style::new().fg(p.text)),
            Span::styled("_", Style::new().fg(p.highlight).bold()),
        ],
        Theme::Dusk => {
            let mut spans = vec![Span::styled("✧ ", Style::new().fg(p.text))];
            spans.extend(gradient("━━ ", p.accent, p.highlight, Style::new()));
            spans.extend(gradient("yt-tui", p.text, p.accent, Style::new().bold()));
            spans
        }
    }
}

/// A key hint: the key on a small tag, the label after it.
pub fn hint(key: &str, what: &str) -> Vec<Span<'static>> {
    let mut spans = tag(key.to_string(), accent());
    let label = match current() {
        Theme::Arcane(_) | Theme::Abyss | Theme::Frost | Theme::Sakura | Theme::Dusk => what.to_string(),
        Theme::Phosphor(_) | Theme::Solitude | Theme::Chameleon => what.to_lowercase(),
        _ => what.to_uppercase(),
    };
    spans.push(Span::styled(format!(" {label}   "), Style::new().fg(dim())));
    spans
}

/// The picture for the empty and loading screens, `width` columns wide.
pub fn scene(width: u16) -> Vec<Line<'static>> {
    let mut lines = match current() {
        Theme::Neon(_) => synthwave(width),
        Theme::Stark => arc_reactor(width),
        Theme::Arcane(_) => magic_circle(width),
        Theme::Eclipse => eclipse(width),
        Theme::Abyss => jellyfish(width),
        Theme::Forge => anvil(width),
        Theme::Frost => polar_night(width),
        Theme::Phosphor(_) => monitor(width),
        Theme::Sakura => moonlit_branch(width),
        Theme::Tempest => storm(width),
        Theme::Obsidian => arrowhead(width),
        Theme::Solitude | Theme::Chameleon => dusk(width),
        Theme::Dusk => afterglow(width),
    };
    // Every row the full width: centred as lines, the picture keeps its shape.
    let w = width.clamp(18, 44) as usize;
    for line in &mut lines {
        let gap = w.saturating_sub(line.width());
        if gap > 0 {
            line.spans.push(Span::raw(" ".repeat(gap)));
        }
    }
    lines
}

fn centred(text: &str, w: usize, style: Style) -> Line<'static> {
    let len = text.chars().count();
    Line::from(vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2)), Span::styled(text.to_string(), style)])
}

/// A striped sun going down behind a grid floor.
fn synthwave(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let w = width.clamp(18, 44) as usize;
    let mut lines = Vec::new();
    // The sun, drawn in half blocks: rows of a circle, yellow fading into
    // magenta, with stripes cut out of its lower half.
    let rows = 5usize;
    let radius = (w as f64 * 0.32).min(12.0);
    for row in 0..rows {
        let y = (row as f64 + 0.5) / rows as f64; // 0 top .. 1 bottom (the horizon)
        let half = radius * (1.0 - (1.0 - y) * (1.0 - y)).sqrt().max(0.0);
        let half = if row == 0 { half * 0.75 } else { half };
        let span_w = (half * 2.0).round() as usize;
        let pad = w.saturating_sub(span_w) / 2;
        let colour = mix(p.mid, p.accent, y);
        let glyph = if row >= 2 && row % 2 == 0 { "▀" } else { "█" };
        lines.push(Line::from(vec![
            Span::raw(" ".repeat(pad)),
            Span::styled(glyph.repeat(span_w), Style::new().fg(colour)),
        ]));
    }
    // The horizon, then the floor's rays fanning out.
    lines.push(Line::from(gradient(&"━".repeat(w), p.accent, p.highlight, Style::new())));
    for row in 0..3usize {
        let mut s = String::new();
        let spread = 2 + row * 3;
        for i in 0..w {
            let off = i as isize - (w / 2) as isize;
            let on = off.unsigned_abs() % spread == 0;
            s.push(if !on { ' ' } else if off < 0 { '╱' } else if off > 0 { '╲' } else { '│' });
        }
        lines.push(Line::styled(s, Style::new().fg(mix(p.accent, p.faint, row as f64 / 3.0))));
    }
    lines
}

/// An arc reactor: a glowing core in a ring of coils, under a readout.
fn arc_reactor(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let w = width.clamp(18, 44) as usize;
    let ring = Style::new().fg(p.accent);
    let coil = Style::new().fg(p.dim);
    let core = Style::new().fg(p.highlight).bold();
    let row = |parts: Vec<(&str, Style)>| -> Line<'static> {
        let len: usize = parts.iter().map(|(s, _)| s.chars().count()).sum();
        let mut spans = vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2))];
        spans.extend(parts.into_iter().map(|(s, st)| Span::styled(s.to_string(), st)));
        Line::from(spans)
    };
    // every row 14 wide, so centring each keeps the drawing square
    vec![
        row(vec![("  ╭─", ring), ("▮▮▮▮▮▮", coil), ("─╮  ", ring)]),
        row(vec![("╭─╯ ", ring), ("▮", coil), ("╭──╮", ring), ("▮", coil), (" ╰─╮", ring)]),
        row(vec![("│   ", ring), ("▮", coil), ("│", ring), ("◉◉", core), ("│", ring), ("▮", coil), ("   │", ring)]),
        row(vec![("╰─╮ ", ring), ("▮", coil), ("╰──╯", ring), ("▮", coil), (" ╭─╯", ring)]),
        row(vec![("  ╰─", ring), ("▮▮▮▮▮▮", coil), ("─╯  ", ring)]),
        Line::raw(""),
        centred("[ REACTOR ONLINE ]", w, Style::new().fg(p.mid)),
    ]
}

/// A magic circle among the stars: rings, runes and a star at the heart.
fn magic_circle(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let w = width.clamp(18, 44) as usize;
    let violet = Style::new().fg(p.accent);
    let rose = Style::new().fg(p.highlight);
    let star = Style::new().fg(p.mid).bold();
    let faint = Style::new().fg(p.dim);
    let row = |parts: Vec<(&str, Style)>| -> Line<'static> {
        let len: usize = parts.iter().map(|(s, _)| s.chars().count()).sum();
        let mut spans = vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2))];
        spans.extend(parts.into_iter().map(|(s, st)| Span::styled(s.to_string(), st)));
        Line::from(spans)
    };
    // every row 17 wide, so centring each keeps the circle round
    vec![
        row(vec![("✧   ", faint), ("· ᚠ · ᚱ ·", rose), ("   ✧", faint)]),
        row(vec![("  ╭─", violet), ("ᛟ", rose), ("───────", violet), ("ᛉ", rose), ("─╮  ", violet)]),
        row(vec![("  │   ", violet), ("╲ ✦ ╱", rose), ("   │  ", violet)]),
        row(vec![("· ᛞ ", rose), ("──  ", violet), ("✦", star), ("  ──", violet), (" ᚹ ·", rose)]),
        row(vec![("  │   ", violet), ("╱ ✦ ╲", rose), ("   │  ", violet)]),
        row(vec![("  ╰─", violet), ("ᛒ", rose), ("───────", violet), ("ᛗ", rose), ("─╯  ", violet)]),
        row(vec![("✧   ", faint), ("· ᛃ · ᛜ ·", rose), ("   ✧", faint)]),
    ]
}

/// The sun at totality: a dark moon in a ring of light, the corona's rays
/// round it, the diamond ring's bead on its edge.
fn eclipse(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let w = width.clamp(18, 44) as usize;
    let ring = Style::new().fg(p.accent).bold();
    let ray = Style::new().fg(p.mid);
    let star = Style::new().fg(p.highlight);
    let faint = Style::new().fg(p.dim);
    let bead = Style::new().fg(Color::White).bold();
    let row = |parts: Vec<(&str, Style)>| -> Line<'static> {
        let len: usize = parts.iter().map(|(s, _)| s.chars().count()).sum();
        let mut spans = vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2))];
        spans.extend(parts.into_iter().map(|(s, st)| Span::styled(s.to_string(), st)));
        Line::from(spans)
    };
    // every row 17 wide, so centring each keeps the disc round
    vec![
        row(vec![("·", faint), ("   ╲   ", ray), ("│", ray), ("   ╱   ", ray), ("✧", star)]),
        row(vec![("  ─ ", ray), ("╭──────", ring), ("◆", bead), ("╮", ring), (" ─  ", ray)]),
        row(vec![("──  ", ray), ("│       │", ring), ("  ──", ray)]),
        row(vec![("  ─ ", ray), ("╰───────╯", ring), (" ─  ", ray)]),
        row(vec![("✧", star), ("   ╱   ", ray), ("│", ray), ("   ╲   ", ray), ("·", faint)]),
        Line::raw(""),
        centred("⟨ TOTALITY ⟩", w, Style::new().fg(p.highlight)),
    ]
}

/// A jellyfish drifting over the sea floor, bubbles rising past it.
fn jellyfish(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let w = width.clamp(18, 44) as usize;
    let bell = Style::new().fg(p.accent).bold();
    let glow = Style::new().fg(p.highlight);
    let tentacle = Style::new().fg(p.dim);
    let bubble = Style::new().fg(p.mid);
    let floor = Style::new().fg(p.faint);
    let row = |parts: Vec<(&str, Style)>| -> Line<'static> {
        let len: usize = parts.iter().map(|(s, _)| s.chars().count()).sum();
        let mut spans = vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2))];
        spans.extend(parts.into_iter().map(|(s, st)| Span::styled(s.to_string(), st)));
        Line::from(spans)
    };
    // every row 17 wide, so centring each keeps the creature upright
    vec![
        row(vec![("   ∘             ", bubble)]),
        row(vec![("     ", bell), ("╭─────╮", bell), ("   ° ", bubble)]),
        row(vec![("  ∘ ", bubble), ("╱", bell), (" ◦ ◦ ◦ ", glow), ("╲", bell), ("    ", bell)]),
        row(vec![("    ", bell), ("╰┬┴┬┴┬┴┬╯", bell), ("    ", bell)]),
        row(vec![("     ", tentacle), ("┊ ╎ ┊ ╎", tentacle), ("     ", tentacle)]),
        row(vec![("    ", tentacle), ("┊ ╎ ┊ ╎", tentacle), ("   ", tentacle), ("∘", bubble), ("  ", tentacle)]),
        row(vec![("≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈", floor)]),
    ]
}

/// Rows of a picture, each in its own colours, centred as a block.
fn picture(width: u16, rows: Vec<Vec<(&str, Color)>>, caption: Option<(&str, Color)>) -> Vec<Line<'static>> {
    let w = width.clamp(18, 44) as usize;
    let mut lines: Vec<Line<'static>> = rows
        .into_iter()
        .map(|parts| {
            let len: usize = parts.iter().map(|(s, _)| s.chars().count()).sum();
            let mut spans = vec![Span::raw(" ".repeat(w.saturating_sub(len) / 2))];
            spans.extend(parts.into_iter().map(|(s, c)| Span::styled(s.to_string(), Style::new().fg(c))));
            Line::from(spans)
        })
        .collect();
    if let Some((text, colour)) = caption {
        lines.push(Line::raw(""));
        lines.push(centred(text, w, Style::new().fg(colour)));
    }
    lines
}

/// An anvil on a floor of lava, sparks flying off its face.
fn anvil(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    // every row 17 wide
    picture(width, vec![
        vec![("   ·  ✶  ·  ✶    ", p.highlight)],
        vec![("  ✶   ·", p.highlight), ("╲│╱", p.mid), ("·   ·  ", p.highlight)],
        vec![("▀▀▀▀▀", p.dim), ("█████████", p.accent), ("▀▀ ", p.dim)],
        vec![("     ▀███████▀   ", p.dim)],
        vec![("       █████     ", p.dim)],
        vec![("     ▄███████▄   ", p.dim)],
        vec![("≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈", p.mid)],
    ], Some(("▰ IRON IS HOT ▰", p.accent)))
}

/// The aurora over a range of icy peaks, a frozen lake below.
fn polar_night(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    picture(width, vec![
        vec![("  ·  ❄    ·   ❅  ", p.text)],
        vec![("░▒▒░░", p.highlight), ("▒▒▒░░", p.mid), ("░▒▒░░▒░", p.highlight)],
        vec![("      ╱╲     ·   ", p.accent)],
        vec![("  ╱╲ ╱  ╲  ╱╲    ", p.accent)],
        vec![(" ╱  ╳    ╲╱  ╲   ", p.accent)],
        vec![("╱  ╱ ╲   ╱    ╲  ", p.dim)],
        vec![("═════════════════", p.faint)],
    ], Some(("❄ the long night ❄", p.highlight)))
}

/// A monitor on its stand, a trace and a hex dump on its face.
fn monitor(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    picture(width, vec![
        vec![("┌───────────────┐", p.dim)],
        vec![("│", p.dim), (" > _           ", p.accent), ("│", p.dim)],
        vec![("│", p.dim), (" ∿∿╱╲∿∿╱╲∿∿╱╲∿ ", p.highlight), ("│", p.dim)],
        vec![("│", p.dim), (" 0F3A 77C1 9E2 ", p.accent), ("│", p.dim)],
        vec![("└───────────────┘", p.dim)],
        vec![("      ▀▀▀▀▀      ", p.faint)],
    ], Some(("READY.", p.mid)))
}

/// A flowering branch across a full moon, petals falling to a pond.
fn moonlit_branch(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let moon = Color::Rgb(255, 240, 225);
    picture(width, vec![
        vec![("  ✿     ·   ", p.accent), ("▄▄▄", moon), ("  ", p.accent)],
        vec![("──", p.dim), ("❀", p.accent), ("───╮    ", p.dim), ("█████", moon), (" ", p.dim)],
        vec![("  ❁   ", p.accent), ("╰─", p.dim), ("✿", p.accent), ("─  ", p.dim), ("▀▀▀", moon), ("  ", p.dim)],
        vec![("    ·    ❀     · ", p.accent)],
        vec![("  ❀   ·      ✿   ", p.accent)],
        vec![("∽∽∽∽∽∽∽∽∽", p.mid), ("▬▬▬", moon), ("∽∽∽∽∽", p.mid)],
    ], Some(("❀ in bloom ❀", p.highlight)))
}

/// A storm at sea: cloud, slanting rain, a lighthouse and its lamp.
fn storm(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    picture(width, vec![
        vec![("▒▓▓▒░░▒▓▓▓▒░░▒▓▒░", p.dim)],
        vec![("░▒▒░ ", p.dim), ("╲", p.accent), (" ░▒░", p.dim), ("╲", p.accent), ("  ░▒░ ", p.dim)],
        vec![(" ╲   ╲", p.accent), ("│", p.mid), ("  ╲  ╲  ", p.accent), ("◆─", p.mid)],
        vec![("   ╲  ╲   ╲    ", p.accent), ("█", p.text), (" ", p.accent)],
        vec![(" ╲   ╱  ╲     ╲", p.accent), ("█", p.mid), (" ", p.accent)],
        vec![("≈~≈≈~~≈≈~≈~~≈≈~≈≈", p.faint)],
    ], Some(("ϟ STORM WARNING ϟ", p.mid)))
}

/// A knapped arrowhead of black glass, its facets catching the light, a
/// glint at its point, lying over cracks with ember in them.
fn arrowhead(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let facet = mix(p.accent, p.ink, 0.55);
    let shade = mix(p.accent, p.ink, 0.8);
    picture(width, vec![
        vec![("        ✦        ", p.highlight)],
        vec![("       ╱", p.accent), ("◆", p.highlight), ("╲       ", p.accent)],
        vec![("      ╱", p.accent), ("◢", facet), ("◣", shade), ("◢", facet), ("╲      ", p.accent)],
        vec![("     ╱", p.accent), ("◥◤", shade), ("◢", facet), ("◣◥", shade), ("╲     ", p.accent)],
        vec![("    ╱", p.accent), ("◢◣", facet), ("◥◤", shade), ("◢◣", facet), ("◥", shade), ("╲    ", p.accent)],
        vec![("    ╲", p.accent), ("▔▔▔▔▔▔▔", p.dim), ("╱    ", p.accent)],
        vec![("──╱╲───", p.faint), ("╲╱", p.mid), ("────", p.faint), ("╱╲", p.mid), ("──", p.faint)],
    ], Some(("◆ VOLCANIC GLASS ◆", p.highlight)))
}

/// The night of its wallpaper: the Milky Way running down the sky in ink
/// on old paper, and a lone figure on the right holding a star.
fn dusk(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let faint = mix(p.highlight, p.ink, 0.6);
    let band = mix(p.highlight, p.ink, 0.3);
    // every row 17 wide
    picture(width, vec![
        vec![(" ·      ·    ·   ", faint)],
        vec![("    ·", faint), ("∙∴·∙", band), ("    ·   ", faint)],
        vec![(" ·    ", faint), ("∵∙∴∙", band), ("     ", faint), ("●", p.highlight), (" ", p.ink)],
        vec![("   ·    ", faint), ("∙∵∙", band), ("  ", faint), ("✦", p.highlight), ("▐█", p.mid), (" ", p.ink)],
        vec![("  ·      ", faint), ("·∙", band), ("   ", faint), ("▐▌", p.mid), (" ", p.ink)],
    ], Some(("— solitude —", p.dim)))
}

/// The evening seen from orbit: a ringed planet lit from the sunset side,
/// its ring crossing it, stars and a crescent moon round it.
fn afterglow(width: u16) -> Vec<Line<'static>> {
    let p = palette();
    let star = mix(p.text, p.ink, 0.35);
    let faint = mix(p.accent, p.ink, 0.5);
    let ring = mix(p.highlight, p.ink, 0.15);
    // every row 17 wide
    picture(width, vec![
        vec![("  ·    ", faint), ("✧", star), ("      ", faint), ("☽", p.text), ("  ", faint)],
        vec![("     ", faint), ("▗▄", p.accent), ("███", p.accent), ("▄▖", p.mid), ("   · ", faint)],
        vec![(" ━━", mix(ring, p.ink, 0.5)), ("━━", ring), ("█", p.accent), ("█████", p.mid), ("█", p.highlight), ("━━", ring), ("━━ ", mix(ring, p.ink, 0.5))],
        vec![("     ", faint), ("▝▀", p.mid), ("███", p.highlight), ("▀▘", p.highlight), ("     ", faint)],
        vec![(" ·        ", faint), ("✧", p.accent), ("    · ", faint)],
    ], Some(("✧ dusk ✧", p.dim)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The look is global: tests that change it take turns.
    static LOOK: Mutex<()> = Mutex::new(());

    #[test]
    fn gradient_runs_end_to_end() {
        let spans = gradient("abc", Color::Rgb(0, 0, 0), Color::Rgb(200, 100, 50), Style::new());
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].style.fg, Some(Color::Rgb(0, 0, 0)));
        assert_eq!(spans[2].style.fg, Some(Color::Rgb(200, 100, 50)));
    }

    #[test]
    fn every_scene_fits_its_width() {
        let _turn = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        for theme in Theme::ALL {
            set(theme);
            for w in [1u16, 18, 30, 80] {
                for line in scene(w) {
                    assert_eq!(line.width(), (w.clamp(18, 44)) as usize, "{theme:?} at {w}");
                }
            }
        }
        set(Theme::Neon(Sign::Magenta));
    }

    #[test]
    fn scene_rows_line_up() {
        let _turn = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        for theme in [Theme::Stark, Theme::Arcane(Colourway::Moonsteel), Theme::Eclipse, Theme::Abyss, Theme::Forge, Theme::Frost,
                      Theme::Phosphor(Tube::Ultraviolet), Theme::Sakura, Theme::Tempest, Theme::Obsidian, Theme::Solitude,
                      Theme::Dusk, Theme::Chameleon] {
            set(theme);
            let lines = scene(44);
            let widths: Vec<usize> = lines.iter().take(5).map(|l| l.width()).collect();
            assert!(widths.windows(2).all(|w| w[0] == w[1]), "{theme:?}: {widths:?}");
        }
        set(Theme::Neon(Sign::Magenta));
    }

    #[test]
    fn reads_kshells_theme() {
        let config = "[bar]\nname = \"bar\"\n\n[theme]\nname = \"Stark\"  # trademark\naccent = \"#fff\"\n";
        assert_eq!(kshell_theme(config), Some(Theme::Stark));
        assert_eq!(kshell_theme("[theme]\nname = \"Rose Pine\"\n"), None);
        assert_eq!(kshell_theme("[bar]\nname = \"Arcane\"\n"), None, "only the [theme] section counts");
        assert_eq!(kshell_theme("[theme]\nname = \"Arcane Moonsteel\"\n"), Some(Theme::Arcane(Colourway::Moonsteel)));
    }

    #[test]
    fn arcane_keeps_its_colourway() {
        let _turn = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        for name in ["arcane", "arcane-bloodmoon", "Arcane Verdant", "moonsteel"] {
            let theme = Theme::parse(name).unwrap();
            set(theme);
            assert_eq!(current(), theme, "{name}");
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
        set(Theme::Arcane(Colourway::Moonsteel));
        assert_eq!(palette().accent, Color::Rgb(111, 159, 216));
        set(Theme::Tempest);
        assert_eq!(current(), Theme::Tempest);
        set(Theme::Neon(Sign::Magenta));
    }

    #[test]
    fn phosphor_keeps_its_tube() {
        let _turn = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(kshell_theme("[theme]\nname = \"Phosphor Ultraviolet\"\n"), Some(Theme::Phosphor(Tube::Ultraviolet)));
        for name in ["phosphor", "Phosphor Ultraviolet", "phosphor-ultraviolet"] {
            let theme = Theme::parse(name).unwrap();
            set(theme);
            assert_eq!(current(), theme, "{name}");
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
        assert_eq!(palette().accent, Color::Rgb(255, 79, 216));
        assert_eq!(Theme::Phosphor(Tube::Ultraviolet).next(), Theme::Sakura);
        set(Theme::Neon(Sign::Magenta));
    }

    #[test]
    fn neon_keeps_its_signs() {
        let _turn = LOOK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(kshell_theme("[theme]\nname = \"Neon Violet\"\n"), Some(Theme::Neon(Sign::Violet)));
        for name in ["neon", "Neon Violet", "neon-violet"] {
            let theme = Theme::parse(name).unwrap();
            set(theme);
            assert_eq!(current(), theme, "{name}");
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
        assert_eq!(palette().accent, Color::Rgb(168, 58, 255));
        assert_eq!(Theme::Neon(Sign::Violet).next(), Theme::Stark);
        set(Theme::Neon(Sign::Magenta));
    }

    #[test]
    fn names_and_cycling() {
        assert_eq!(Theme::parse("ARCANE"), Some(Theme::Arcane(Colourway::Amethyst)));
        assert_eq!(Theme::parse("hud"), Some(Theme::Stark));
        assert_eq!(Theme::parse("auto"), None);
        assert_eq!(Theme::Neon(Sign::Magenta).next(), Theme::Stark);
        assert_eq!(Theme::Arcane(Colourway::Amethyst).next(), Theme::Eclipse);
        assert_eq!(Theme::Arcane(Colourway::Moonsteel).next(), Theme::Eclipse);
        assert_eq!(Theme::Abyss.next(), Theme::Forge);
        assert_eq!(Theme::Tempest.next(), Theme::Obsidian);
        assert_eq!(Theme::Obsidian.next(), Theme::Solitude);
        assert_eq!(Theme::Solitude.next(), Theme::Dusk);
        assert_eq!(Theme::Dusk.next(), Theme::Chameleon);
        assert_eq!(Theme::Chameleon.next(), Theme::Neon(Sign::Magenta));
        assert_eq!(Theme::parse("Chameleon"), Some(Theme::Chameleon));
        assert_eq!(kshell_theme("[theme]\nname = \"Dusk\"\n"), Some(Theme::Dusk));
        assert_eq!(kshell_theme("[theme]\nname = \"Dusk Nebula\"\n"), Some(Theme::Dusk));
        assert_eq!(Theme::parse("Solitude"), Some(Theme::Solitude));
        assert_eq!(kshell_theme("[theme]\nname = \"Solitude\"\n"), Some(Theme::Solitude));
        assert_eq!(Theme::parse("Obsidian"), Some(Theme::Obsidian));
        assert_eq!(Theme::parse("storm"), Some(Theme::Tempest));
        assert_eq!(Theme::parse("Eclipse"), Some(Theme::Eclipse));
        assert_eq!(Theme::parse("deep sea"), Some(Theme::Abyss));
    }
}
