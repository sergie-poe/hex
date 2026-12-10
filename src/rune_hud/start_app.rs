//! Labs › App tracking's badge (macOS): the icon of the app a dictation
//! started in, in a circle left of the HUD's plate, for as long as the HUD
//! shows. Someone who moved on to another app can still see where the
//! recording began.
//!
//! The listener names the app at each shortcut start ([`started`]). Its icon
//! loads off the listener thread once per app and is kept, and the HUD's view
//! draws it beside the plate the compositor drew last, in the plate's own
//! colour and hairline rim, rebuilt every frame while it shows so it follows
//! the plate's spring. It is observational only: no hit region, never focused. Hidden in the notch island and beside the
//! notch in the menu bar, where the plate has no room on its left.

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use rune::{Color, El, OverlayHandle, el};

use super::dot_scope::{self, Pose};
use super::hud_placement::Layout;
use super::{Hud, WINDOW};

/// Gap between the badge and the plate's left end, plate pt.
const GAP: f32 = 6.0;
/// The icon's share of the badge's diameter.
const ICON_SHARE: f32 = 0.82;
/// The width of the plate's hairline rim, plate pt (`rune_hud.wgsl`).
const RIM: f32 = 0.6;
/// The size icons are rasterized at, pt (Rune draws them at 2×).
const ICON_PT: f32 = 32.0;

/// The HUD's overlay, set once by `rune_hud::install`.
static OVERLAY: OnceLock<OverlayHandle<Hud>> = OnceLock::new();
/// Counts starts, so an icon that loads after a newer start never shows.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// What the HUD shows of the app its dictation started in.
#[derive(Default)]
pub(super) struct StartApp {
    icon: Option<rune::Pixels>,
    generation: u64,
    /// Whether the last view drew the badge.
    built: AtomicBool,
}

impl StartApp {
    /// Whether the compositor has to draw the view's layer: an icon to show,
    /// or a badge the last view drew that must now go.
    pub(super) fn wants_ui(&self) -> bool {
        self.icon.is_some() || self.built()
    }

    pub(super) fn built(&self) -> bool {
        self.built.load(Ordering::Acquire)
    }

    /// The HUD hid: the next dictation names its own app.
    pub(super) fn clear(&mut self) {
        self.icon = None;
    }
}

pub(super) fn install(overlay: OverlayHandle<Hud>) {
    let _ = OVERLAY.set(overlay);
}

/// A shortcut started a capture in the app `pid` (`None` when unknown, or
/// with Labs › App tracking off): the badge drops the last dictation's app
/// and shows this one's once its icon has loaded.
pub(crate) fn started(pid: Option<i32>) {
    let Some(overlay) = OVERLAY.get() else {
        return;
    };
    let generation = GENERATION.fetch_add(1, Ordering::AcqRel) + 1;
    overlay.update(move |hud, _| {
        hud.start_app.generation = generation;
        hud.start_app.icon = None;
    });
    if !crate::labs::app_tracking() {
        return;
    }
    let Some(path) = pid.and_then(bundle_path) else {
        return;
    };
    let show = move |overlay: &OverlayHandle<Hud>, icon: rune::Pixels| {
        overlay.update(move |hud, _| {
            if hud.start_app.generation == generation {
                hud.start_app.icon = Some(icon);
            }
        });
    };
    if let Some(icon) = cached(&path) {
        show(overlay, icon);
        return;
    }
    let overlay = overlay.clone();
    let spawned = std::thread::Builder::new()
        .name("hud-start-app".into())
        .spawn(move || {
            if let Some(icon) = load(&path) {
                show(&overlay, icon);
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "could not load the start app's icon");
    }
}

/// Loaded icons by app bundle, kept for the process: one per app a dictation
/// started in.
fn icons() -> &'static Mutex<HashMap<PathBuf, rune::Pixels>> {
    static ICONS: OnceLock<Mutex<HashMap<PathBuf, rune::Pixels>>> = OnceLock::new();
    ICONS.get_or_init(Mutex::default)
}

fn cached(path: &Path) -> Option<rune::Pixels> {
    icons()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(path)
        .cloned()
}

/// Rasterizes `path`'s Finder icon, waiting for Rune's image worker.
fn load(path: &Path) -> Option<rune::Pixels> {
    static CACHE: OnceLock<rune::ImageCache> = OnceLock::new();
    let image = CACHE
        .get_or_init(|| rune::ImageCache::new(Arc::new(|| {})))
        .app_icon(path, ICON_PT);
    if let Err(error) = image.wait() {
        tracing::debug!(path = %path.display(), %error, "no icon for the start app");
        return None;
    }
    let icon = image.pixels().clone();
    icons()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(path.to_owned(), icon.clone());
    Some(icon)
}

#[cfg(target_os = "macos")]
fn bundle_path(pid: i32) -> Option<PathBuf> {
    use objc2::rc::autoreleasepool;
    use objc2_app_kit::NSRunningApplication;
    autoreleasepool(|_| {
        NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?
            .bundleURL()?
            .path()
            .map(|path| path.to_string().into())
    })
}

#[cfg(not(target_os = "macos"))]
fn bundle_path(_pid: i32) -> Option<PathBuf> {
    None
}

/// The badge for the view, beside the plate the compositor drew last, or
/// `None` when there is nothing to show or no room. Records whether it drew.
pub(super) fn badge(hud: &Hud) -> Option<El> {
    let badge = build(hud);
    hud.start_app
        .built
        .store(badge.is_some(), Ordering::Release);
    badge
}

fn build(hud: &Hud) -> Option<El> {
    let icon = hud.start_app.icon.as_ref()?;
    // The classic indicator draws its own way, without the view's layer.
    if crate::labs::classic_indicator() {
        return None;
    }
    let frame = hud.drawn.as_ref()?;
    let pose = &frame.pose;
    if pose.opacity <= 0.005 {
        return None;
    }
    let [x, y, size] = place(pose, hud.layout)?;
    let palette = dot_scope::palette(true, pose, frame.tuning.saturation);
    let plate = if crate::labs::liquid_glass_hud() {
        // The glass plate's smoked body, as `DotUniforms::new_with_hud` tints it.
        let [r, g, b] = crate::rune_ui::glass::GLASS.tint;
        [r, g, b, frame.tuning.glass_tint.clamp(0.0, 1.0)]
    } else {
        palette.plate
    };
    // The plate's hairline rim, about 0.6 pt wide as the shader draws it.
    let rim_width = RIM * size / pose.height.max(1.0);
    let inner = (size * ICON_SHARE).round();
    Some(
        el().key("hud-start-app")
            .absolute(x, y)
            .size(size, size)
            .radius(size * 0.5)
            .fill(srgb(plate))
            .border(rim_width, srgb(palette.rim))
            .center()
            .opacity(pose.opacity)
            .a11y_hidden()
            .child(
                el().key("icon")
                    .size(inner, inner)
                    .pixels_fit(icon, rune::SurfaceFit::Fit),
            ),
    )
}

/// A Rune colour from the sRGB values the HUD's shader is written in. Rune's
/// colours are linear, so the plate's near-black read as is comes out grey.
fn srgb([r, g, b, a]: [f32; 4]) -> Color {
    use rune::color::srgb_decode;
    Color {
        r: srgb_decode(r),
        g: srgb_decode(g),
        b: srgb_decode(b),
        a,
    }
}

/// The badge's `[x, y, diameter]` in window points: as tall as the plate and
/// `GAP` left of its left end, or `None` where it has no room.
fn place(pose: &Pose, layout: Layout) -> Option<[f32; 3]> {
    if layout.island.is_some() || layout.anchor_left {
        return None;
    }
    let scale = pose.scale.max(0.001) * layout.fit.max(0.01);
    let size = pose.height * scale;
    let plate_left = WINDOW.0 * 0.5 + layout.center[0] - pose.width * scale * 0.5;
    let x = plate_left - GAP * scale - size;
    if x < 0.0 || size < 1.0 {
        return None;
    }
    let y = WINDOW.1 * 0.5 + layout.center[1] - size * 0.5;
    Some([x, y, size])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rune_hud::hud_placement::Island;

    fn pose(width: f32, height: f32, scale: f32) -> Pose {
        Pose {
            width,
            height,
            scale,
            opacity: 1.0,
            softness: 0.0,
            cool: 0.0,
            fail: 0.0,
            glow: 0.0,
            grid: 0.0,
            live: 1.0,
            reveal: 1.0,
            level: 0.0,
            clock: 0.0,
            done: 0.0,
            shift: 0.0,
        }
    }

    #[test]
    fn the_badge_sits_left_of_the_plate_as_tall_as_it() {
        let [x, y, size] = place(&pose(112.0, 26.0, 1.0), Layout::default()).unwrap();
        assert_eq!(size, 26.0);
        let plate_left = WINDOW.0 * 0.5 - 56.0;
        assert!((x + size + GAP - plate_left).abs() < 1e-4);
        assert!((y + size * 0.5 - WINDOW.1 * 0.5).abs() < 1e-4);
    }

    #[test]
    fn the_badge_follows_the_plate_as_it_narrows_and_scales() {
        let wide = place(&pose(112.0, 26.0, 1.0), Layout::default()).unwrap();
        let narrow = place(&pose(76.0, 26.0, 1.0), Layout::default()).unwrap();
        assert!((narrow[0] - wide[0] - 18.0).abs() < 1e-4);
        let small = place(&pose(112.0, 26.0, 0.5), Layout::default()).unwrap();
        assert_eq!(small[2], 13.0);
    }

    #[test]
    fn the_badge_takes_the_plates_srgb_colour_as_rune_reads_it() {
        // The plate's 17/255 sRGB is about 0.0056 linear; read as linear it
        // would show as about 72/255, a grey ring around a near-black plate.
        let plate = srgb([17.0 / 255.0, 17.0 / 255.0, 20.0 / 255.0, 0.94]);
        assert!(plate.r < 0.01 && plate.b < 0.01, "{plate:?}");
        assert_eq!(plate.a, 0.94);
        assert_eq!(srgb([1.0, 1.0, 1.0, 0.11]).r, 1.0);
    }

    #[test]
    fn no_badge_in_the_notch_or_beside_it() {
        let island = Layout {
            island: Some(Island::default()),
            ..Layout::default()
        };
        assert!(place(&pose(112.0, 26.0, 1.0), island).is_none());
        let beside = Layout {
            anchor_left: true,
            ..Layout::default()
        };
        assert!(place(&pose(112.0, 26.0, 1.0), beside).is_none());
    }
}
