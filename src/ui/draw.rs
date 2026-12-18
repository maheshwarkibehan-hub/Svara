use super::*;
#[path = "surface.rs"]
mod surface;
use surface::Surface;
const INK: u32 = 0x211f1e;

const PAPER: u32 = 0xffffff;
const BRAND: u32 = 0xee4b1a;
const LIGHT: u32 = 0xf6f5f2;

fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | (c >> 16)
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub unsafe fn font(size: i32, weight: i32) -> HFONT {
    CreateFontW(
        -size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET as _,
        0,
        0,
        CLEARTYPE_QUALITY as _,
        0,
        w!("Segoe UI"),
    )
}
struct Canvas {
    surface: Option<Surface>,
    dc: HDC,
    hud: bool,
    hover: i32,
    hits: Vec<(bool, RECT, i32)>,
}
impl Canvas {
    unsafe fn pad(&self, r: RECT, radius: i32, color: u32) {
        if let Some(s) = &self.surface {
            return s.pad(r, radius, color);
        }
        let b = CreateSolidBrush(rgb(color));
        if radius == 0 {
            FillRect(self.dc, &r, b);
            DeleteObject(b);
            return;
        }
        let old = SelectObject(self.dc, b);
        RoundRect(
            self.dc,
            r.left,
            r.top,
            r.right,
            r.bottom,
            radius * 2,
            radius * 2,
        );
        SelectObject(self.dc, old);
        DeleteObject(b);
    }
    unsafe fn text(&self, mut r: RECT, s: &str, size: i32, weight: i32, color: u32, flags: u32) {
        if let Some(surface) = &self.surface {
            let _ = surface.text(r, s, size, weight, color, flags, false);
            return;
        }
        let f = font(size, weight);
        let prev = SelectObject(self.dc, f);
        SetTextColor(self.dc, rgb(color));
        DrawTextW(
            self.dc,
            wide(s).as_mut_ptr(),
            -1,
            &mut r,
            flags | DT_NOPREFIX | DT_END_ELLIPSIS,
        );
        SelectObject(self.dc, prev);
        DeleteObject(f);
    }
    unsafe fn line(&self, x: i32, y: i32, w: i32, s: &str, size: i32, weight: i32, color: u32) {
        self.text(
            rect(x, y, w, size + 10),
            s,
            size,
            weight,
            color,
            DT_SINGLELINE | DT_VCENTER,
        )
    }
    unsafe fn btn(&mut self, id: i32, r: RECT, s: &str, bg: u32, fg: u32) {
        let color = if self.hover == id {
            match bg {
                INK => 0x443a36,
                BRAND => 0xcf3a0b,
                _ => 0xebe6e0,
            }
        } else {
            bg
        };
        self.pad(r, (r.bottom - r.top) / 2, color);
        self.text(r, s, 14, 600, fg, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        self.hits.push((self.hud, r, id));
    }
}
impl App {
    pub(super) unsafe fn paint(&mut self, h: HWND, out: HDC) {
        let hud = h == self.hud;
        let mut bounds = RECT::default();
        GetClientRect(h, &mut bounds);
        let (w, hgt) = (bounds.right, bounds.bottom);
        if w <= 0 || hgt <= 0 {
            return;
        }
        let dc = CreateCompatibleDC(out);
        let bmp = CreateCompatibleBitmap(out, w, hgt);
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as _);
        SelectObject(dc, GetStockObject(NULL_PEN));
        let mut c = Canvas {
            surface: Surface::begin(dc, w, hgt, if hud { 2 } else { 0 }),
            dc,
            hud,
            hover: self.hover,
            hits: vec![],
        };
        let mut logo = None;
        if hud {
            self.preview_ui(&mut c)
        } else {
            let mut hc = windows_sys::Win32::UI::Accessibility::HIGHCONTRASTW::default();
            hc.cbSize = std::mem::size_of_val(&hc) as _;
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                hc.cbSize,
                (&mut hc as *mut windows_sys::Win32::UI::Accessibility::HIGHCONTRASTW).cast(),
                0,
            );
            self.s.high = hc.dwFlags & 1 != 0;
            let mut anim = 1i32;
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut anim as *mut i32).cast(),
                0,
            );
            self.s.motion = anim != 0 && !self.p.reduce && !self.s.high;
            let t = palette(self.p.dark, self.s.high);
            MOTION.with(|m| m.set(self.s.motion));
            let old = COLORS.with(|v| v.replace(t));
            if old != t {
                for target in [self.editor, self.comparison[0], self.comparison[1]] {
                    SendMessageW(target, WM_USER + 67, 0, rgb(t.paper) as isize);
                    let mut fmt = [0u32; 29];
                    fmt[0] = 116;
                    fmt[1] = 0x40000000;
                    fmt[5] = rgb(t.ink);
                    SendMessageW(target, WM_USER + 68, 4, fmt.as_ptr() as isize);
                    SendMessageW(target, WM_USER + 68, 0, fmt.as_ptr() as isize);
                }
                let dark = (self.p.dark && !self.s.high) as i32;
                windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                    self.main,
                    20,
                    (&dark as *const i32).cast(),
                    4,
                );
                for ptr in [self.editor, self.search, self.key, self.variant, self.dict] {
                    refresh(ptr)
                }
            }
            let mut page = Page {
                a: self,
                c: &c,
                t,
                w,
                h: hgt,
                x: 0,
                r: 0,
                ids: vec![],
            };
            page.layout();
            if page.a.s.expanded || w >= 1200 && !page.a.s.collapsed {
                logo = Some((21, 30, 31))
            }
            let ids = page.ids;
            for id in self.s.actions.iter().filter(|id| !ids.contains(id)) {
                show(*id as HWND, false)
            }
            self.s.actions = ids;
        }
        if let Some(surface) = c.surface.take() {
            if hud && matches!(self.stage, Review | Error) {
                logo = Some((18, 16, 26))
            }
            if !surface.finish() {
                refresh(h);
                SelectObject(dc, old);
                DeleteObject(bmp);
                DeleteDC(dc);
                return;
            }
        }
        if let Some((x, y, size)) = logo {
            DrawIconEx(dc, x, y, self.icon, size, size, 0, null_mut(), DI_NORMAL);
        }
        self.hits.retain(|x| x.0 != hud);
        self.hits.extend(c.hits);
        BitBlt(out, 0, 0, w, hgt, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
    unsafe fn preview_ui(&self, c: &mut Canvas) {
        c.pad(rect(-1, -1, 453, 163), 0, INK);
        if !matches!(self.stage, Review | Error) {
            let t = self.transition_time();
            let travel = |t: f32| {
                if self.leaving {
                    10. * t * t
                } else {
                    10. * surface::spring(t)
                }
            };
            let y = travel(t);
            let blur = if t >= 1. {
                0.
            } else {
                (travel((t - 0.055).max(0.)) - y).abs() * 1.6
            };
            let live = self.stage == Live;
            if matches!(self.stage, Live | Demo) && !self.leaving {
                c.hits.push((true, rect(0, 0, PILL_WIDTH, PILL_HEIGHT), 20));
            }
            for (i, pair) in self.s.meter.chunks_exact(2).enumerate() {
                let amp = match self.stage {
                    Demo => [0, 2, 4, 2, 6, 8, 4, 6, 5, 2, 5, 4, 1, 3, 1, 0][i],
                    _ if live => (pair[0].max(pair[1]).clamp(0., 1.).sqrt() * 9.) as i32,
                    _ => 0,
                };
                let bar = rect(16 + i as i32 * 4, 13 - amp, 3, 4 + amp * 2);
                let color = if c.hover == 20 { 0xffc4a4 } else { 0xff9870 };
                if let Some(target) = &c.surface {
                    target.wave(bar, color, y, blur)
                } else {
                    c.pad(bar, 1, color)
                }
            }
            return;
        }
        if c.surface.is_none() {
            DrawIconEx(c.dc, 18, 16, self.icon, 26, 26, 0, null_mut(), DI_NORMAL);
        }
        let title = match self.stage {
            Review if !self.target => "Saved in Svara editor",
            Review => MODES[self.p.mode],
            _ => "Check Svara",
        };
        c.line(54, 14, 294, title, 17, 650, PAPER);
        c.btn(99, rect(399, 11, 36, 32), "\u{d7}", 0x433f3a, PAPER);
        c.text(
            rect(23, 48, 402, 56),
            if self.stage == Error {
                &self.status
            } else {
                &self.result
            },
            14,
            450,
            PAPER,
            DT_WORDBREAK,
        );
        c.btn(90, rect(21, 111, 122, 35), "Open editor", LIGHT, INK);
        if self.target && self.stage == Review {
            c.btn(91, rect(325, 111, 104, 35), "Insert", BRAND, PAPER)
        }
    }
}
include!("paper.rs");
