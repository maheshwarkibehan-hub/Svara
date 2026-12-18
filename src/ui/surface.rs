use super::{Instant, SetTimer, HWND};
type Scene = (i32, usize, u8);
struct Label {
    r: RECT,
    text: String,
    size: i32,
    weight: i32,
    color: u32,
    flags: u32,
}
#[derive(Default)]
struct Transition {
    scene: Option<Scene>,
    start: Option<Instant>,
    before: Vec<Label>,
    current: Vec<Label>,
    progress: f32,
    nav: i32,
}
// Residual displacement of a damped spring, normalized to one short transition.
pub(super) fn spring(t: f32) -> f32 {
    if t >= 1. {
        return 0.;
    }
    (-6. * t).exp() * ((8. * t).cos() + 0.75 * (8. * t).sin())
}
use super::{DT_CENTER, DT_SINGLELINE, DT_VCENTER, HDC, RECT};
use std::{cell::RefCell, collections::HashMap};
use windows::{
    core::{w, Result},
    Win32::Graphics::{
        Direct2D::{Common::*, *},
        DirectWrite::*,
        Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
        Gdi,
    },
};

// Keep the large page bitmap separate from small owner-drawn controls.
// Take the target out while painting: Win32 may synchronously paint a child.
thread_local! {
    static CACHE: RefCell<[Option<Surface>;3]> = const { RefCell::new([None,None,None]) };
}
pub(super) struct Surface {
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    write: IDWriteFactory,
    formats: RefCell<HashMap<(i32, i32, u32, bool), IDWriteTextFormat>>,
    slot: usize,
    motion: RefCell<Transition>,
}
fn bounds(r: RECT, y: i32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.left as _,
        top: (r.top + y) as _,
        right: r.right as _,
        bottom: (r.bottom + y) as _,
    }
}
impl Surface {
    unsafe fn new(slot: usize) -> Result<Self> {
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.,
            dpiY: 96.,
            ..Default::default()
        })?;
        let brush = target.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
        Ok(Self {
            target,
            brush,
            write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
            formats: Default::default(),
            slot,
            motion: Default::default(),
        })
    }
    pub unsafe fn begin(dc: HDC, width: i32, height: i32, slot: usize) -> Option<Self> {
        let s = match CACHE.with(|c| c.borrow_mut()[slot].take()) {
            Some(s) => s,
            None => Self::new(slot).ok()?,
        };
        s.target
            .BindDC(
                Gdi::HDC(dc),
                &windows::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                },
            )
            .ok()?;
        s.target.BeginDraw();
        Some(s)
    }
    pub unsafe fn finish(self) -> bool {
        if self.target.EndDraw(None, None).is_err() {
            return false;
        }
        let slot = self.slot;
        CACHE.with(|c| c.borrow_mut()[slot] = Some(self));
        true
    }
    unsafe fn color(&self, c: u32, alpha: f32) {
        self.brush.SetColor(&D2D1_COLOR_F {
            r: (c >> 16) as f32 / 255.,
            g: ((c >> 8) & 255) as f32 / 255.,
            b: (c & 255) as f32 / 255.,
            a: alpha,
        });
    }
    pub unsafe fn pad(&self, r: RECT, radius: i32, color: u32) {
        self.color(color, 1.);
        let rect = bounds(r, 0);
        if radius == 0 {
            self.target.FillRectangle(&rect, &self.brush)
        } else {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect,
                    radiusX: radius as _,
                    radiusY: radius as _,
                },
                &self.brush,
            )
        }
    }
    pub unsafe fn text(
        &self,
        r: RECT,
        s: &str,
        size: i32,
        weight: i32,
        color: u32,
        flags: u32,
        icon: bool,
    ) -> Result<()> {
        let mut formats = self.formats.borrow_mut();
        let key = (size, weight, flags, icon);
        if let std::collections::hash_map::Entry::Vacant(entry) = formats.entry(key) {
            let f = self.write.CreateTextFormat(
                if icon {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI")
                },
                None,
                DWRITE_FONT_WEIGHT(weight),
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size as f32,
                w!("en-US"),
            )?;
            if flags & DT_CENTER != 0 {
                f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?
            }
            if flags & DT_VCENTER != 0 {
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?
            }
            if flags & DT_SINGLELINE != 0 {
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?
            }
            let sign = self.write.CreateEllipsisTrimmingSign(&f)?;
            f.SetTrimming(
                &DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    ..Default::default()
                },
                &sign,
            )?;
            entry.insert(f);
        }
        let mut m = self.motion.borrow_mut();
        // Only page copy moves. Editable fields, icons and navigation stay fixed.
        let animate = self.slot == 0 && r.left >= m.nav && size >= 13;
        let t = if animate { m.progress } else { 1. };
        if animate {
            m.current.push(Label {
                r,
                text: s.into(),
                size,
                weight,
                color,
                flags,
            });
        }
        let alpha = ((t - 0.19) / 0.57).clamp(0., 1.);
        let y = 9. * spring(((t - 0.19) / 0.81).max(0.));
        self.draw_label(r, s, &formats[&key], color, alpha, y);
        Ok(())
    }
    unsafe fn draw_label(
        &self,
        r: RECT,
        s: &str,
        format: &IDWriteTextFormat,
        color: u32,
        alpha: f32,
        y: f32,
    ) {
        if alpha <= 0. {
            return;
        }
        let chars = s.encode_utf16().collect::<Vec<_>>();
        let samples = if alpha < 0.96 { 5 } else { 1 };
        let spread = 3. * (1. - alpha);
        self.color(color, 1. - (1. - alpha).powf(1. / samples as f32));
        for i in 0..samples {
            let dy = y + (i - samples / 2) as f32 * spread * 0.5;
            let mut b = bounds(r, 0);
            b.top += dy;
            b.bottom += dy;
            self.target.DrawText(
                &chars,
                format,
                &b,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
    pub unsafe fn begin_page(&self, h: HWND, scene: Scene, enabled: bool, nav: i32) {
        let mut m = self.motion.borrow_mut();
        m.nav = nav;
        if enabled && m.scene.is_some() && m.scene != Some(scene) {
            m.before = std::mem::take(&mut m.current);
            m.start = Some(Instant::now());
        }
        if !enabled {
            m.start = None;
        }
        m.current.clear();
        m.scene = Some(scene);
        m.progress = m
            .start
            .map_or(1., |v| (v.elapsed().as_secs_f32() / 0.24).min(1.));
        if m.progress >= 1. {
            m.start = None;
            m.before.clear();
            return;
        }
        SetTimer(h, 3, 16, None);
        let out = (m.progress / 0.38).min(1.);
        if out < 1. {
            let formats = self.formats.borrow();
            for l in &m.before {
                if let Some(f) = formats.get(&(l.size, l.weight, l.flags, false)) {
                    self.draw_label(l.r, &l.text, f, l.color, 1. - out, -7. * out * out);
                }
            }
        }
    }
    pub unsafe fn wave(&self, r: RECT, color: u32, y: f32, blur: f32) {
        let samples = if blur > 0.35 { 7 } else { 1 };
        self.color(color, if samples == 1 { 1. } else { 0.35 });
        for i in 0..samples {
            let mut rect = bounds(r, 0);
            let dy = y + (i - samples / 2) as f32 * blur / 3.;
            rect.top += dy;
            rect.bottom += dy;
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect,
                    radiusX: 1.5,
                    radiusY: 1.5,
                },
                &self.brush,
            );
        }
    }
}

#[test]
fn spring_arrives_and_settles() {
    assert_eq!(spring(0.), 1.);
    assert!(spring(0.4) < 0.);
    assert!(spring(0.9).abs() < 0.01);
    assert_eq!(spring(1.), 0.);
}
