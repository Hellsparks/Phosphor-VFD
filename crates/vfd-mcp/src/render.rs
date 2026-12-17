//! Schematic preview of a page: an SVG in the skin's colors, rasterised to PNG
//! so an assistant can put it next to a reference picture and compare. It
//! shows layout, kinds, labels and bindings; the real look is the panel's.

use std::fmt::Write;

use vfd_core::{ControlKind, Output, Page};

pub struct Palette {
    pub fg: &'static str,
    pub dim: &'static str,
    pub warn: &'static str,
    pub screen: &'static str,
}

pub fn palette(skin: &str) -> Palette {
    let (fg, dim, warn, screen) = match skin {
        "aegis" => ("#9cd4ff", "#6f8fa8", "#ffb547", "#03060a"),
        "anvil" => ("#b8e07a", "#8a9f66", "#ff8a3d", "#060803"),
        "argo" => ("#ffd23f", "#b09a4a", "#ff5a4f", "#070604"),
        "crusader" => ("#7cc4ff", "#8ea7bd", "#ffb547", "#050a10"),
        "drake" => ("#ffb547", "#b08a55", "#ff5a4f", "#080502"),
        "misc" => ("#7cf08a", "#6fa778", "#ffb547", "#030805"),
        "origin" => ("#e8d3a2", "#a8a092", "#ff9e7a", "#08080a"),
        "rsi" => ("#bfefff", "#7ea3b0", "#ffb547", "#03070a"),
        _ => ("#4fe3c1", "#6fa597", "#ffb547", "#040706"),
    };
    Palette {
        fg,
        dim,
        warn,
        screen,
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Text that fits roughly in `w` pixels at `size`.
fn fit(s: &str, w: f32, size: f32) -> String {
    let max = ((w / (size * 0.62)).floor() as usize).max(1);
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}

pub fn svg(page: &Page, skin: &str, show_bindings: bool) -> String {
    let p = palette(skin);
    let (w, h) = (page.canvas.w, page.canvas.h);
    let mut s = String::new();
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="DejaVu Sans Mono, Consolas, monospace">"#
    );
    let _ = write!(s, r#"<rect width="{w}" height="{h}" fill="{}"/>"#, p.screen);
    for x in (0..w as i32).step_by(40) {
        let _ = write!(
            s,
            r#"<line x1="{x}" y1="0" x2="{x}" y2="{h}" stroke="{}" stroke-opacity="0.05"/>"#,
            p.fg
        );
    }
    for y in (0..h as i32).step_by(40) {
        let _ = write!(
            s,
            r#"<line x1="0" y1="{y}" x2="{w}" y2="{y}" stroke="{}" stroke-opacity="0.05"/>"#,
            p.fg
        );
    }
    for c in &page.controls {
        let r = c.rect;
        let (x, y, cw, ch) = (r.x, r.y, r.w, r.h);
        let warn = c.accent.as_deref() == Some("warn") || c.kind == ControlKind::Hold;
        let col = if warn { p.warn } else { p.fg };
        let cx = x + cw / 2.0;
        let label = esc(&fit(&c.label.to_uppercase(), cw - 8.0, 14.0));
        match c.kind {
            ControlKind::Label => {
                let _ = write!(
                    s,
                    r#"<text x="{}" y="{}" font-size="13" fill="{}" letter-spacing="2">{label}</text>"#,
                    x + 2.0,
                    y + ch * 0.75,
                    p.dim
                );
                let _ = write!(
                    s,
                    r#"<line x1="{x}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-opacity="0.4"/>"#,
                    y + ch - 1.0,
                    x + cw,
                    y + ch - 1.0,
                    p.dim
                );
                continue;
            }
            ControlKind::Deco => {
                let shape = c.shape.as_deref().unwrap_or("frame");
                match shape {
                    "rule" => {
                        let my = y + ch / 2.0;
                        let _ = write!(
                            s,
                            r#"<line x1="{x}" y1="{my}" x2="{}" y2="{my}" stroke="{col}" stroke-opacity="0.35"/><rect x="{}" y="{}" width="10" height="3" fill="{col}" fill-opacity="0.6"/>"#,
                            x + cw,
                            cx - 5.0,
                            my - 1.5
                        );
                    }
                    "hatch" => {
                        let _ = write!(
                            s,
                            r#"<rect x="{x}" y="{y}" width="{cw}" height="{ch}" fill="{col}" fill-opacity="0.07"/>"#
                        );
                    }
                    _ => {
                        let _ = write!(
                            s,
                            r#"<rect x="{x}" y="{y}" width="{cw}" height="{ch}" fill="{col}" fill-opacity="0.02" stroke="{col}" stroke-opacity="0.25"/>"#
                        );
                        if !c.label.is_empty() {
                            let _ = write!(
                                s,
                                r#"<text x="{cx}" y="{}" font-size="13" fill="{}" text-anchor="middle" letter-spacing="2">{label}</text>"#,
                                y + 18.0,
                                p.dim
                            );
                        }
                    }
                }
                continue;
            }
            _ => {
                let k = (ch * 0.35).min(24.0);
                let pts = match c.shape.as_deref() {
                    Some("hex") => Some(format!(
                        "{},{y} {},{y} {},{} {},{} {},{} {x},{}",
                        x + k,
                        x + cw - k,
                        x + cw,
                        y + ch / 2.0,
                        x + cw - k,
                        y + ch,
                        x + k,
                        y + ch,
                        y + ch / 2.0
                    )),
                    Some("chevron_left") => Some(format!(
                        "{},{y} {},{y} {},{} {},{} {x},{}",
                        x + k,
                        x + cw,
                        x + cw,
                        y + ch,
                        x + k,
                        y + ch,
                        y + ch / 2.0
                    )),
                    Some("chevron_right") => Some(format!(
                        "{x},{y} {},{y} {},{} {},{} {x},{}",
                        x + cw - k,
                        x + cw,
                        y + ch / 2.0,
                        x + cw - k,
                        y + ch,
                        y + ch
                    )),
                    Some("tab") => Some(format!(
                        "{x},{y} {},{y} {},{} {},{} {},{} {x},{}",
                        x + cw - 12.0,
                        x + cw,
                        y + 12.0,
                        x + cw,
                        y + ch,
                        x + 12.0,
                        y + ch,
                        y + ch - 12.0
                    )),
                    _ => None,
                };
                if let Some(pts) = pts {
                    let _ = write!(
                        s,
                        r#"<polygon points="{pts}" fill="{col}" fill-opacity="0.04" stroke="{col}" stroke-opacity="0.45"/>"#
                    );
                } else {
                    let _ = write!(
                        s,
                        r#"<rect x="{x}" y="{y}" width="{cw}" height="{ch}" rx="4" fill="{col}" fill-opacity="0.04" stroke="{col}" stroke-opacity="0.45"/>"#
                    );
                }
            }
        }
        match c.kind {
            ControlKind::Toggle | ControlKind::Rocker => {
                let lw = (cw * 0.5).min(60.0);
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="{}" width="{lw}" height="5" rx="2" fill="{col}" fill-opacity="0.8"/>"#,
                    cx - lw / 2.0,
                    y + 10.0
                );
                if c.kind == ControlKind::Rocker {
                    let _ = write!(
                        s,
                        r#"<text x="{}" y="{}" font-size="10" fill="{}">OFF</text><text x="{}" y="{}" font-size="10" fill="{col}" text-anchor="end">ON</text>"#,
                        x + 6.0,
                        y + ch - 6.0,
                        p.dim,
                        x + cw - 6.0,
                        y + ch - 6.0
                    );
                }
            }
            ControlKind::Slider => {
                let n = ((ch - 50.0) / 14.0).floor().max(2.0) as i32;
                for i in 0..n {
                    let sy = y + 28.0 + i as f32 * 14.0;
                    let on = i >= n * 2 / 3;
                    let _ = write!(
                        s,
                        r#"<rect x="{}" y="{sy}" width="{}" height="9" fill="{col}" fill-opacity="{}"/>"#,
                        x + 8.0,
                        cw - 16.0,
                        if on { 0.7 } else { 0.12 }
                    );
                }
            }
            ControlKind::Knob => {
                let rad = (cw.min(ch) * 0.3).max(8.0);
                let _ = write!(
                    s,
                    r#"<circle cx="{cx}" cy="{}" r="{rad}" fill="none" stroke="{col}" stroke-width="3" stroke-opacity="0.7"/>"#,
                    y + ch / 2.0
                );
            }
            ControlKind::Dpad => {
                let cy = y + ch / 2.0;
                let a = cw.min(ch) * 0.28;
                for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
                    let (tx, ty) = (cx + dx * a, cy + dy * a);
                    let _ = write!(
                        s,
                        r#"<circle cx="{tx}" cy="{ty}" r="{}" fill="{col}" fill-opacity="0.15" stroke="{col}" stroke-opacity="0.6"/>"#,
                        a * 0.45
                    );
                }
            }
            ControlKind::Triangle => {
                let cy = y + ch / 2.0 + 8.0;
                let a = (cw.min(ch - 30.0) * 0.42).max(10.0);
                let (lx, rx, ty, by) = (cx - a, cx + a, cy - a * 0.6, cy + a * 0.8);
                let _ = write!(
                    s,
                    r#"<polygon points="{lx},{ty} {rx},{ty} {cx},{by}" fill="{col}" fill-opacity="0.08" stroke="{col}" stroke-opacity="0.7" stroke-width="2"/><circle cx="{cx}" cy="{}" r="5" fill="{col}"/>"#,
                    (ty + ty + by) / 3.0
                );
            }
            ControlKind::Xypad => {
                let a = (cw.min(ch - 30.0) * 0.45).max(10.0);
                let cy = y + ch / 2.0 + 8.0;
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{col}" stroke-opacity="0.7" stroke-width="2"/><line x1="{}" y1="{cy}" x2="{}" y2="{cy}" stroke="{col}" stroke-opacity="0.4"/><line x1="{cx}" y1="{}" x2="{cx}" y2="{}" stroke="{col}" stroke-opacity="0.4"/><rect x="{}" y="{}" width="10" height="10" fill="{col}"/>"#,
                    cx - a,
                    cy - a,
                    a * 2.0,
                    a * 2.0,
                    cx - a,
                    cx + a,
                    cy - a,
                    cy + a,
                    cx - 5.0,
                    cy - 5.0
                );
            }
            ControlKind::Custom => {
                let _ = write!(
                    s,
                    r#"<text x="{cx}" y="{}" font-size="10" fill="{}" text-anchor="middle">⟨{}⟩</text>"#,
                    y + 16.0,
                    p.dim,
                    esc(c.component.as_deref().unwrap_or("?"))
                );
            }
            ControlKind::Stepper => {
                let _ = write!(
                    s,
                    r#"<text x="{}" y="{}" font-size="28" fill="{col}" text-anchor="middle">−</text><text x="{}" y="{}" font-size="28" fill="{col}" text-anchor="middle">+</text>"#,
                    x + cw * 0.2,
                    y + ch * 0.62,
                    x + cw * 0.8,
                    y + ch * 0.62
                );
            }
            ControlKind::Lamp => {
                let _ = write!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="6" fill="{col}" fill-opacity="0.8"/>"#,
                    x + 14.0,
                    y + ch / 2.0
                );
            }
            ControlKind::Gauge => {
                let _ = write!(
                    s,
                    r#"<rect x="{}" y="{}" width="{}" height="8" fill="{col}" fill-opacity="0.15"/><rect x="{}" y="{}" width="{}" height="8" fill="{col}" fill-opacity="0.7"/>"#,
                    x + 8.0,
                    y + ch - 28.0,
                    cw - 16.0,
                    x + 8.0,
                    y + ch - 28.0,
                    (cw - 16.0) * 0.66
                );
            }
            _ => {}
        }
        let ty = match c.kind {
            ControlKind::Slider => y + 18.0,
            ControlKind::Lamp => y + ch / 2.0 + 5.0,
            ControlKind::Gauge => y + 22.0,
            ControlKind::Dpad | ControlKind::Triangle | ControlKind::Xypad => y + 18.0,
            _ => y + ch / 2.0 + 5.0,
        };
        let (tx, anchor) = if c.kind == ControlKind::Lamp {
            (x + 28.0, "start")
        } else {
            (cx, "middle")
        };
        let _ = write!(
            s,
            r#"<text x="{tx}" y="{ty}" font-size="14" font-weight="bold" fill="{col}" text-anchor="{anchor}">{label}</text>"#
        );
        if show_bindings {
            let mut b = match &c.output {
                Output::None => c
                    .feedback
                    .as_ref()
                    .map(|f| format!("◉ {}", f.signal))
                    .unwrap_or_default(),
                o => o.short_label(),
            };
            if b.is_empty() && c.dirs.is_some() {
                b = "DIRS".into();
            }
            if !c.sc.is_empty() {
                b = format!("{b} · {}", c.sc[0].action);
            }
            if !b.is_empty() && ch >= 40.0 && c.kind != ControlKind::Lamp {
                let _ = write!(
                    s,
                    r#"<text x="{cx}" y="{}" font-size="10" fill="{}" text-anchor="middle">{}</text>"#,
                    y + ch - 6.0,
                    p.dim,
                    esc(&fit(&b, cw - 6.0, 10.0))
                );
            }
        }
    }
    s.push_str("</svg>");
    s
}

/// Rasterise an SVG. `scale` 0.25..=2.
pub fn png(svg: &str, scale: f32) -> Result<Vec<u8>, String> {
    use resvg::{tiny_skia, usvg};
    let opt = usvg::Options {
        font_family: "DejaVu Sans Mono".into(),
        ..Default::default()
    };
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers {
        font: &fonts,
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(svg, &opt, &resolvers).map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = scale.clamp(0.25, 2.0);
    let (w, h) = (
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    );
    let mut pix = tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or("image too large")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pix.as_mut(),
    );
    pix.encode_png().map_err(|e| e.to_string())
}
