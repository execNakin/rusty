use super::*;

#[derive(Default)]
pub(super) struct Record {
    surface: Option<ImageId>,
    angle: f32,
    last: Option<f64>,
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

impl Desk {
    pub(super) fn vinyl_stage(&mut self, ui: &mut Ui, a: Rect, song: &Track) {
        let w = a.width();
        let compact = w < 670.;
        let bottom = if compact { 248. } else { 220. };
        let d = (a.height() - bottom - 24.).min(w * 0.64).min(800.);
        let disc = Rect::from_center_size(a.center() - vec2(0., bottom * 0.5), vec2(d, d));
        let mid = disc.center();
        let running = self.audio.is_playing() && !ui.ctx.theme.reduce_motion;
        let record = &mut self.v.stage.vinyl;
        record.advance(ui.ctx.time, running);
        if running {
            ui.ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
        let angle = record.angle;
        let id = *record.surface.get_or_insert_with(|| surface(ui.ctx));
        let label = disc.shrink(d * 0.177);
        let p = &mut ui.painter();
        p.shadow(disc, d / 2., 28., Color::black(0.55));
        p.image(disc, d / 2., id, rect(0., 0., 1., 1.), Color::WHITE);
        p.stroke(disc, d / 2., 1., Color::hex(0xf1ba90).fade(0.45));
        if let Some((id, fade, aspect)) = self.photo_ready(ui.ctx, &song.art, label.width()) {
            ui.painter()
                .turned(angle, |p| p.image(label, d / 2., id, fill_uv(aspect, label), Color::white(fade)));
        } else {
            self.cover(ui, label, &song.art, true, Icon::Music);
        }
        let hub = disc.shrink(d * 0.466);
        ui.painter().fill(hub, d / 2., Color::hex(0x120e10));
        ui.painter().stroke(hub, d / 2., 1.5, Color::white(0.32));
        if ui.ctx.input.pointer.is_none_or(|pt| (pt - mid).length() <= d / 2.) {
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
                self.vinyl_card(ui, card(-1.), &prev, -1);
            }
            let queue = self.audio.upcoming.clone();
            if let Some(next) = queue.first() {
                self.vinyl_card(ui, card(1.), &next.track, 1);
            }
        }
        let width = w.min(660.);
        self.deck(ui, sub(a, (w - width) * 0.5, disc.bottom() - a.top() - 24., width, DECK), Some(a));
    }

    fn vinyl_card(&mut self, ui: &mut Ui, a: Rect, track: &Track, step: i8) {
        let caption = if step < 0 { tr("Previous") } else { tr("Next") };
        let (r, hover) = hit(ui, ("vinyl", step), a, &format!("{caption} · {}", track.title));
        let a = a.translate(vec2(0., -4. * hover));
        let rim = Color::hex(0xffc399);
        ui.painter().turned(-0.035 * step as f32, |p| {
            p.shadow(a, 16., 22., Color::black(0.36));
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
