use super::*;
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
    dc: HDC,
    hud: bool,
    hover: i32,
    hits: Vec<(bool, RECT, i32)>,
}
impl Canvas {
    unsafe fn pad(&self, r: RECT, radius: i32, color: u32) {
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
        self.pad(r, 11, color);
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
            dc,
            hud,
            hover: self.hover,
            hits: vec![],
        };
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
            let ids = page.ids;
            for id in self.s.actions.iter().filter(|id| !ids.contains(id)) {
                show(*id as HWND, false)
            }
            self.s.actions = ids;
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
        let dt = (self.slide.elapsed().as_secs_f32() / 0.16).min(1.);
        let y = (if !self.s.motion {
            0.
        } else if self.leaving {
            dt * dt
        } else {
            (1. - dt).powi(3)
        } * 17.) as i32;
        SetViewportOrgEx(c.dc, 0, y, null_mut());
        DrawIconEx(c.dc, 18, 16, self.icon, 26, 26, 0, null_mut(), DI_NORMAL);
        let title = match self.stage {
            Demo => "Preview only",
            Review if self.deadline.is_some() => "Check before sending",
            Review => MODES[self.p.mode],
            Error => "Check Svara",
            Live if self.remaining > 0 => "Still listening…",
            _ => &self.status,
        };
        c.line(54, 14, 294, title, 17, 650, PAPER);
        if let Some(d) = self.deadline {
            c.line(
                346,
                16,
                50,
                &format!(
                    "{:.1}s",
                    d.saturating_duration_since(Instant::now()).as_secs_f32()
                ),
                14,
                600,
                0xffac88,
            );
        }
        c.btn(99, rect(399, 11, 36, 32), "×", 0x433f3a, PAPER);
        if matches!(self.stage, Live | Demo) {
            if self.stage == Live {
                for (i, v) in self.s.meter.iter().enumerate() {
                    let a = (v.sqrt() * 18.) as i32;
                    c.pad(rect(25 + i as i32 * 5, 78 - a, 2, a * 2 + 1), 1, 0xff9870);
                }
                c.line(
                    206,
                    64,
                    225,
                    &format!(
                        "{}:{:02}    {}",
                        self.started.elapsed().as_secs() / 60,
                        self.started.elapsed().as_secs() % 60,
                        if self.target {
                            self.s.destination.as_str()
                        } else {
                            "Svara editor"
                        }
                    ),
                    14,
                    500,
                    PAPER,
                );
            } else {
                c.line(
                    23,
                    65,
                    400,
                    "This is where you’ll review your draft.",
                    16,
                    400,
                    PAPER,
                );
            }
            c.line(
                23,
                115,
                290,
                if self.stage == Demo {
                    "No audio or network used"
                } else {
                    "Esc to cancel"
                },
                14,
                500,
                0xd7d1cb,
            );
            if self.stage == Live {
                c.btn(20, rect(344, 111, 86, 35), "Stop", PAPER, INK)
            }
        } else if matches!(self.stage, Review | Error) {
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
            if self.deadline.is_some() {
                c.btn(92, rect(230, 111, 84, 35), "Pause", LIGHT, INK)
            }
            if self.target && self.stage == Review {
                c.btn(
                    91,
                    rect(325, 111, 104, 35),
                    if self.deadline.is_some() {
                        "Send"
                    } else {
                        "Insert"
                    },
                    BRAND,
                    PAPER,
                )
            }
        } else {
            c.line(
                23,
                70,
                395,
                if self.stage == Sent {
                    "Done"
                } else {
                    "Sarvam AI"
                },
                16,
                500,
                0xffb491,
            );
        }
    }
}
include!("paper.rs");
