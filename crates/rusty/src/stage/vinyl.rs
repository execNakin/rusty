use super::*;
use rusty_player::Spectrum;
use std::time::Duration;

/// Bars of the spectrum around the record.
const RING: usize = 64;

#[derive(Default)]
pub(super) struct Record {
    surface: Option<ImageId>,
    angle: f32,
    last: Option<f64>,
    spectrum: Option<Spectrum>,
    levels: Vec<f32>,
    edges: Vec<f32>,
    sampled: f64,
    needle: Option<(u64, f32)>,
}

impl Record {
    fn advance(&mut self, now: f64, running: bool) {
        let last = std::mem::replace(&mut self.last, running.then_some(now));
        if let (true, Some(last)) = (running, last) {
            let dt = (now - last).clamp(0., 0.1) as f32;
            self.angle = (self.angle + dt * std::f32::consts::TAU / 24.) % std::f32::consts::TAU;
        }
    }
}

// The specular reflections stay under the light while the printed label turns.
// Bake the grooves once per window, never on the playback thread.
fn surface(ctx: &mut Context) -> ImageId {
    const N: usize = 768;
    let mut pixels = vec![0; N * N * 4];
    for (i, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        let x = (i % N) as f32 + 0.5 - N as f32 * 0.5;
        let y = (i / N) as f32 + 0.5 - N as f32 * 0.5;
        let r2 = x * x + y * y;
        if r2 < 230. * 230. || r2 > 385. * 385. {
            pixel.copy_from_slice(&[12, 10, 12, 255]);
            continue;
        }
        let r = r2.sqrt();
        let axis = 0.64 * x - 0.77 * y;
        let light = r2 / (r2 + 58. * axis * axis);
        let groove = 0.82 + 0.14 * (r * 2.1).sin() + 0.04 * (r * 0.51).sin();
        let glow = if r > 378. || r < 253. { 0. } else { 218. * light * groove };
        let base = (16. + 22. * y * y / r2 / (1. + 30. * x * x / r2)) * groove;
        pixel.copy_from_slice(&[(base + glow) as u8, (base + glow * 0.69) as u8, (base + 2. + glow * 0.49) as u8, 255]);
    }
    ctx.add_image(N as u32, N as u32, pixels)
}

/// A vivid color from the cover, or the accent when it has none.
fn glow_color(song: &Track) -> Color {
    let Some(hex) = song.color else { return accent_color() };
    let (h, s, _) = Color::hex(hex).to_hsv();
    Color::from_hsv(h, s.max(0.45), 0.78)
}

impl Desk {
    pub(super) fn vinyl_stage(&mut self, ui: &mut Ui, a: Rect, song: &Track) {
        let w = a.width();
        let compact = w < 670.;
        let bottom = if compact { 248. } else { 220. };
        let d = (a.height() - bottom - 24.).min(w * 0.64).min(800.);
        let disc = Rect::from_center_size(a.center() - vec2(0., bottom * 0.5), vec2(d, d));
        let shift = if self.extra.reduce || self.v.bar_old.is_none() {
            0.
        } else {
            1. - phase(ui.ctx.time, self.v.bar_since, 0.48)
        };
        if shift > 0. {
            ui.ctx.request_repaint();
        }
        let disc = disc.translate(vec2(self.v.bar_sign * d * 0.18 * shift, 0.));
        let mid = disc.center();
        let live = self.audio.is_playing();
        let running = live && !ui.ctx.theme.reduce_motion;
        let remote = self.remote_target().is_some();
        let no_spectrum = self.extra.eq_no_spectrum;
        let finishes = ["Black", "Gold", "Smoke", "Ice", "Rose"];
        let visuals = ["Spectrum", "Orbit", "Galaxy", "Minimal", "Aurora", "Liquid", "Analog"];
        let finish = self.extra.vinyl_finish % finishes.len();
        let visual = self.extra.vinyl_visual % visuals.len();
        if w >= 470. && a.height() >= 450. {
            let left = sub(a, 0., 52., 104., 32.);
            if pill(ui, "finish", left, finishes[finish], Some(Icon::Palette), false) {
                self.extra.vinyl_finish = (finish + 1) % finishes.len();
                self.save();
            }
            if pill(ui, "visual", left.translate(vec2(0., 38.)), visuals[visual], None, false) {
                self.extra.vinyl_visual = (visual + 1) % visuals.len();
                self.save();
            }
            if self.audio.duration_ms > 0 && !song.uri.is_empty() {
                let mark = self.extra.song_marks.get(&song.uri).copied();
                let label = mark.map(format_ms).unwrap_or_else(|| tr("Save").to_owned());
                let area = sub(a, w - 110., 52., 106., 32.);
                if pill(ui, "bookmark", area, &label, Some(Icon::Pin), mark.is_some()) {
                    if let Some(time) = mark {
                        self.seek_active(time.min(self.audio.duration_ms));
                    } else {
                        self.extra.song_marks.insert(song.uri.clone(), self.audio.position_ms);
                        self.save();
                    }
                }
                if mark.is_some() && icon(ui, "forget", sub(a, w - 42., 90., 36., 36.), Icon::PinOff, tr("Remove"), false) {
                    self.extra.song_marks.remove(&song.uri);
                    self.save();
                }
            }
        }
        let record = &mut self.v.stage.vinyl;
        record.advance(ui.ctx.time, running);
        if running {
            ui.ctx.request_repaint_after(Duration::from_millis(33));
        }
        let angle = record.angle;
        let glow = glow_color(song);

        // Spectrum taps the same equalizer output the equalizer page reads, and goes quiet without sound.
        record.levels.resize(RING, 0.);
        if record.edges.len() != RING + 1 {
            record.edges = (0..=RING).map(|k| 20. * 1000f32.powf(k as f32 / RING as f32)).collect();
        }
        let mut energy = 0.;
        if !remote && !no_spectrum && visual != 3 {
            if live {
                let period = if self.extra.eco || self.extra.reduce { 0.085 } else { 0.033 };
                let t = ui.ctx.time;
                if t - record.sampled >= period {
                    record
                        .spectrum
                        .get_or_insert_with(Spectrum::default)
                        .read(self.player.equalizer(), &record.edges, &mut record.levels);
                    record.sampled = t;
                }
            } else {
                for v in &mut record.levels {
                    *v *= 0.86;
                }
                if record.levels.iter().any(|v| *v > 0.01) {
                    ui.ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            energy = record.levels.iter().take(RING / 4).sum::<f32>() / (RING as f32 / 4.);
        }

        if remote || no_spectrum || visual == 3 {
            record.levels.fill(0.);
        }
        // A soft halo in the cover's color, breathing with the bass.
        let halo = ui
            .ctx
            .animate(Id::new("vinyl-halo"), (0.26 + 0.22 * energy.clamp(0., 1.)).min(0.75), Tuning::SMOOTH);
        ui.painter().shadow(disc, d / 2., 72., glow.fade(halo));

        // The ring of bars sits just outside the edge and grows outward with the music.
        if energy > 0.001 || record.levels.iter().any(|v| *v > 0.001) {
            let r0 = d * 0.5 + 10.;
            let longest = (d * 0.055).min(44.);
            let step = std::f32::consts::TAU / RING as f32;
            if visual == 6 {
                let (peaks, _) = self.player.equalizer().output_levels();
                for (i, peak) in peaks.into_iter().enumerate() {
                    let start = if i == 0 { 2.55 } else { -0.59 };
                    ui.painter().arc(mid, r0, 5., start, 1.18, Color::white(0.1), Color::white(0.15));
                    let sweep = 1.18 * (1. + peak.max(0.001).log10() / 3.).clamp(0., 1.);
                    ui.painter().arc(mid, r0, 5., start, sweep, glow, WHITE);
                }
            }
            let mut p = ui.painter();
            for (i, v) in record.levels.iter().enumerate() {
                if visual == 6 {
                    break;
                }
                let level = v.clamp(0., 1.);
                if level < 0.004 {
                    continue;
                }
                let len = 2. + longest * level;
                let start = i as f32 * step - step * 0.5 + step * 0.24;
                let sweep = step * 0.52;
                if visual == 4 || visual == 5 {
                    let wave = (start * 4. + angle * 6.).sin();
                    let radius = r0 + len * 0.4 + wave * 5.;
                    let point = mid + vec2(start.cos(), start.sin()) * radius;
                    let size = 12. + len;
                    let color = glow.lerp(accent_color(), wave * 0.5 + 0.5);
                    let spot = Rect::from_center_size(point, Vec2::splat(size));
                    if visual == 4 {
                        p.shadow(spot, size / 2., 24., color.fade(0.36));
                    } else {
                        p.fill(spot, size / 2., color.fade(0.35));
                    }
                    continue;
                }
                if visual == 1 || visual == 2 {
                    let count = if visual == 1 { 1 } else { 4 };
                    for j in 0..count {
                        let phase = start + angle * (1. + j as f32 * 0.25);
                        let dist = r0 + (len + 6.) * (j + 1) as f32 / count as f32;
                        let pt = mid + vec2(phase.cos(), phase.sin()) * dist;
                        let diameter = (2. + level * 9.) / (j + 1) as f32;
                        p.fill(
                            Rect::from_center_size(pt, Vec2::splat(diameter)),
                            Corner::Capsule,
                            glow.lerp(WHITE, level),
                        );
                    }
                    continue;
                }
                p.arc(
                    mid,
                    r0 + longest * 0.5,
                    len,
                    start,
                    sweep,
                    glow.fade(0.20 + 0.45 * level),
                    glow.lerp(WHITE, 0.55).fade(0.30 + 0.6 * level),
                );
            }
        }

        let id = *record.surface.get_or_insert_with(|| surface(ui.ctx));
        let label = disc.shrink(d * 0.177);
        let p = &mut ui.painter();
        p.shadow(disc, d / 2., 28., Color::black(0.55));
        p.image(disc, d / 2., id, rect(0., 0., 1., 1.), Color::WHITE);
        let tint = [0, 0xffb64a, 0xb4afc0, 0x60dfff, 0xff729e][finish];
        if finish != 0 {
            p.gradient(disc, d / 2., Color::hex(tint).fade(0.38), Color::hex(tint).fade(0.06), vec2(0., 1.));
        }
        p.stroke(disc, d / 2., 1., glow.lerp(WHITE, 0.55).fade(0.5));
        if let Some((id, fade, aspect)) = self.photo_ready(ui.ctx, &song.art, label.width()) {
            ui.painter()
                .turned(angle, |p| p.image(label, d / 2., id, fill_uv(aspect, label), Color::white(fade)));
        } else {
            self.cover(ui, label, &song.art, true, Icon::Music);
        }
        let hub = disc.shrink(d * 0.466);
        ui.painter().fill(hub, d / 2., Color::hex(0x120e10));
        ui.painter().stroke(hub, d / 2., 1.5, Color::white(0.32));

        // A tonearm from the top right: off the record while stopped, on the grooves while playing.
        let on = ui.ctx.animate_bool(Id::new("vinyl-arm"), live, Tuning::new(0.55, 0.78)).clamp(0., 1.);
        let mut needle_active = false;
        if d >= 180. {
            let pivot = mid + vec2(d * 0.48, -d * 0.38);
            let rest = mid + vec2(d * 0.54, -d * 0.18);
            let duration = self.audio.duration_ms;
            let progress = self.audio.position_ms as f32 / duration.max(1) as f32;
            let needle = &mut self.v.stage.vinyl.needle;
            let generation = self.audio.playback_generation;
            if needle.is_some_and(|(track, _)| track != generation) {
                *needle = None;
            }
            let tip = |pos: f32| mid + vec2(d * (0.46 - 0.13 * pos.clamp(0., 1.)), d * 0.11);
            let mut end = rest.lerp(tip(progress), on);
            if duration > 0 {
                let handle = Rect::from_center_size(end, Vec2::splat((d * 0.09).max(32.)));
                let r = ui.interact(ui.make_id("needle"), handle, Sense::Drag);
                needle_active = r.held || r.hovered || r.released;
                if r.pressed {
                    *needle = Some((generation, progress.clamp(0., 1.)));
                }
                let drag = r.pointer.map_or(0., |pt| pt.x - ui.ctx.input.press_origin.x);
                let seek = |start: f32| (start - drag / (d * 0.13)).clamp(0., 1.);
                if r.held {
                    if let Some((_, start)) = *needle {
                        let pos = seek(start);
                        end = tip(pos);
                        center(
                            ui,
                            Rect::from_center_size(end + vec2(0., -28.), vec2(90., 24.)),
                            &format_ms((duration as f32 * pos) as u64),
                            14.,
                            Weight::Bold,
                            WHITE,
                        );
                    }
                } else if let Some((_, start)) = needle.take() {
                    if r.released && drag.abs() >= 2. {
                        self.seek_active((duration as f64 * seek(start) as f64) as u64);
                    }
                }
            }
            let dir = (end - pivot).normalized();
            let back = pivot - dir * d * 0.075;
            let metal = Color::hex(0x30292b);
            let shine = Color::white(0.32);
            {
                let mut p = ui.painter();
                p.line(back, end, d * 0.016, Color::black(0.35));
                p.line(pivot, end, d * 0.014, metal);
                p.line(pivot + dir * d * 0.02, end, d * 0.004, shine);
                p.line(back, pivot, d * 0.036, Color::hex(0x201b1d));
                p.line(back, pivot, d * 0.008, Color::white(0.18));
                let head = Rect::from_center_size(end, vec2(d * 0.07, d * 0.028));
                p.turned(dir.y.atan2(dir.x), |p| {
                    p.fill(head, Corner::Capsule, Color::hex(0x1b1618));
                    p.stroke(head, Corner::Capsule, 1., glow.fade(0.55));
                });
                let base = Rect::from_center_size(pivot, Vec2::splat(d * 0.11));
                p.fill(base, d * 0.055, metal);
                p.stroke(base, d * 0.055, 1.2, Color::white(0.22));
                p.fill(Rect::from_center_size(pivot, Vec2::splat(d * 0.04)), d * 0.02, Color::hex(0x120e10));
            }
        }

        if !needle_active && ui.ctx.input.pointer.is_none_or(|pt| (pt - mid).length() <= d / 2.) {
            let r = hit(ui, "art", disc, if self.audio.is_on() { tr("Pause") } else { tr("Play") }).0;
            if r.clicked() {
                self.toggle()
            } else if r.secondary_clicked {
                self.song_menu(ui.ctx)
            }
        }
        let cw = ((w - d) * 0.5 - 22.).min(330.);
        if cw >= 54. {
            let h = (cw * 0.46).clamp(54., 138.);
            let offset = d * 0.5 + (w - d) * 0.25;
            let card = |side: f32| Rect::from_center_size(mid + vec2(side * offset, 0.), vec2(cw, h));
            if let Some(prev) = self.audio.previous.clone() {
                self.vinyl_card(ui, card(-1.), &prev, -1, glow);
            }
            let queue = self.audio.upcoming.clone();
            if let Some(next) = queue.first() {
                self.vinyl_card(ui, card(1.), &next.track, 1, glow);
            }
        }
        let width = w.min(660.);
        self.deck(ui, sub(a, (w - width) * 0.5, disc.bottom() - a.top() - 24., width, DECK), Some(a));
    }

    fn vinyl_card(&mut self, ui: &mut Ui, a: Rect, track: &Track, step: i8, glow: Color) {
        let caption = if step < 0 { tr("Previous") } else { tr("Next") };
        let (r, hover) = hit(ui, ("vinyl", step), a, &format!("{caption} · {}", track.title));
        let a = a.translate(vec2(0., -4. * hover));
        let rim = glow.lerp(Color::hex(0xffc399), 0.5).lerp(WHITE, hover * 0.35);
        let tilt = ui
            .ctx
            .input
            .pointer
            .map_or(0., |pt| ((pt.y - a.center().y) / a.height()).clamp(-0.5, 0.5));
        let turn = if ui.ctx.theme.reduce_motion {
            0.
        } else {
            -0.035 * step as f32 + tilt * hover * 0.12
        };
        ui.painter().turned(turn, |p| {
            p.shadow(a, 16., 22., Color::black(0.36));
            p.shadow(a, 16., 34., glow.fade(0.16 + hover * 0.22));
            p.gradient(a, 16., Color::hex(0x463333).fade(0.86), Color::hex(0x160f18).fade(0.92), vec2(0., 1.));
            p.stroke(a, 16., 1.2, rim.fade(0.38 + hover * 0.5));
        });
        let pad = a.height() * 0.16;
        let side = a.height() - 2. * pad;
        self.cover(ui, sub(a, pad, pad, side, side), &track.art, false, Icon::Music);
        if a.width() >= 150. {
            let row = |y: f32, h: f32| sub(a, a.height(), a.height() * 0.5 + y, a.width() - a.height() - 10., h);
            text(ui, row(-31., 16.), &caption.to_uppercase(), 10., Weight::Bold, rim);
            text(ui, row(-13., 24.), &track.title, 16., Weight::Bold, Color::WHITE);
            text(
                ui,
                row(11., 20.),
                i18n::label(&track.artist_names),
                13.,
                Weight::Regular,
                Color::white(0.76),
            );
        }
        if r.clicked() {
            self.skip(step)
        }
    }
}

#[test]
fn pause_and_resume_preserve_the_record_angle() {
    let mut record = Record::default();
    record.advance(1., true);
    record.advance(1.05, true);
    let angle = record.angle;
    assert!(angle > 0.);
    record.advance(1.1, false);
    record.advance(50., true);
    assert_eq!(record.angle, angle);
    record.advance(50.05, true);
    assert!(record.angle > angle);
}
