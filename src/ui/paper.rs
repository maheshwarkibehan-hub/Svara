use std::collections::HashMap;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED};
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) struct Theme {
    pub(super) paper: u32,
    pub(super) nav: u32,
    pub(super) ink: u32,
    pub(super) dim: u32,
    pub(super) brand: u32,
    rule: u32,
    pub(super) live: u32,
    pub(super) soft: u32,
}
pub(super) fn palette(dark: bool, hc: bool) -> Theme {
    unsafe {
        if hc {
            let p = rgb(GetSysColor(COLOR_WINDOW));
            let ink = rgb(GetSysColor(COLOR_WINDOWTEXT));
            return Theme {
                paper: p,
                nav: p,
                ink,
                dim: ink,
                brand: ink,
                rule: ink,
                live: ink,
                soft: p,
            };
        }
        if dark {
            Theme {
                paper: 0x191a1b,
                nav: 0x141516,
                ink: 0xf3f1eb,
                dim: 0xb7b6af,
                brand: 0xff9771,
                rule: 0x37393a,
                live: 0xff8794,
                soft: 0x342620,
            }
        } else {
            Theme {
                paper: 0xfffefb,
                nav: 0xf6f5f2,
                ink: 0x222321,
                dim: 0x62615d,
                brand: 0xb63b19,
                rule: 0xe4e1da,
                live: 0xb42336,
                soft: 0xfce7da,
            }
        }
    }
}
#[derive(Clone, PartialEq)]
struct Item {
    label: String,
    ico: String,
    style: i32,
    t: Theme,
    disabled: bool,
}
thread_local! {
 static ITEMS:RefCell<HashMap<usize,Item>>=RefCell::new(HashMap::new());
 static COLORS:RefCell<Theme>=RefCell::new(Theme::default());
}
pub unsafe fn field(dc: HDC, _: HWND) -> isize {
    COLORS.with(|v| {
        let t = *v.borrow();
        SetTextColor(dc, rgb(t.ink));
        SetBkColor(dc, rgb(t.paper));
        SetDCBrushColor(dc, rgb(t.paper));
        GetStockObject(DC_BRUSH) as isize
    })
}
pub unsafe fn button(d: &DRAWITEMSTRUCT) {
    let Some(item) = ITEMS.with(|v| v.borrow().get(&(d.hwndItem as usize)).cloned()) else {
        return;
    };
    let t = item.t;
    let dc = d.hDC;
    let w = d.rcItem.right;
    let h = d.rcItem.bottom;
    let mut c = Canvas {
        surface: Surface::begin(dc, w, h, 1),
        dc,
        hud: false,
        hover: 0,
        hits: vec![],
    };
    let saved = SaveDC(dc);
    SetBkMode(dc, TRANSPARENT as _);
    SelectObject(dc, GetStockObject(NULL_PEN));
    let k = item.style;
    let nav = matches!(k, 3 | 4 | 7 | 8 | 11);
    let active = matches!(k, 2 | 4 | 8 | 9);
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    ScreenToClient(d.hwndItem, &mut p);
    let hover = p.x >= 0 && p.y >= 0 && p.x < w && p.y < h;
    let primary = k == 1 || k == 6;
    let bg = if nav { t.nav } else { t.paper };
    let color = if item.disabled {
        bg
    } else if k == 1 {
        t.brand
    } else if k == 6 {
        t.live
    } else if d.itemState & ODS_SELECTED != 0 {
        t.rule
    } else if active {
        t.soft
    } else if hover {
        if nav {
            t.paper
        } else {
            t.nav
        }
    } else {
        bg
    };
    let color = FADE.with(|f| {
        if let Some((old, new, start)) = *f.borrow() {
            let v = d.hwndItem as usize;
            if (v == old || v == new) && !item.disabled && !primary && !active {
                let a = start.elapsed().as_secs_f32() / 0.145;
                return mix(
                    bg,
                    if nav { t.paper } else { t.nav },
                    if v == old { 1. - a } else { a },
                );
            }
        }
        color
    });
    let fg = if item.disabled {
        t.dim
    } else if primary {
        t.paper
    } else if active || k == 5 {
        t.brand
    } else {
        t.ink
    };
    c.pad(rect(-1, -1, w + 3, h + 3), 0, bg);
    c.pad(rect(0, 0, w, h), if primary { h / 2 } else { 9 }, color);
    if active && nav {
        c.pad(rect(0, h / 2 - 9, 3, 18), 1, t.brand);
    }
    if matches!(k, 15 | 16) {
        let on = k == 16;
        c.pad(
            rect(w - 56, h / 2 - 11, 44, 22),
            11,
            if on { t.brand } else { t.dim },
        );
        c.pad(
            rect(w - 53 + if on { 22 } else { 0 }, h / 2 - 8, 16, 16),
            8,
            t.paper,
        );
        c.text(
            rect(4, 0, w - 68, h),
            &item.label,
            14,
            500,
            fg,
            DT_VCENTER | DT_CENTER | DT_SINGLELINE,
        );
    }
    let label = if matches!(k, 15 | 16) || k == 7 || k == 8 || k == 12 {
        ""
    } else {
        item.label.as_str()
    };
    let left = matches!(k, 14 | 3 | 4 | 10 | 11 | 13 | 9);
    let ico = !item.ico.is_empty();
    let mut x = if left { 12 } else { 0 };
    if ico {
        let at = if label.is_empty() {
            (w - 22) / 2
        } else if left {
            11
        } else {
            ((w - 22 - label.chars().count() as i32 * 7) / 2 - 6).max(5)
        };
        if let Some(surface) = &c.surface {
            let _ = surface.text(
                rect(at, 0, 22, h),
                &item.ico,
                18,
                400,
                if active { t.brand } else { fg },
                DT_VCENTER | DT_CENTER | DT_SINGLELINE,
                true,
            );
        } else {
            let f = CreateFontW(
                -17,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET as _,
                0,
                0,
                CLEARTYPE_QUALITY as _,
                0,
                w!("Segoe Fluent Icons"),
            );
            let o = SelectObject(dc, f);
            SetTextColor(dc, rgb(if active { t.brand } else { fg }));
            DrawTextW(
                dc,
                wide(&item.ico).as_mut_ptr(),
                -1,
                &mut rect(at, 0, 22, h),
                DT_VCENTER | DT_CENTER | DT_SINGLELINE,
            );
            SelectObject(dc, o);
            DeleteObject(f);
        }
        x = if left { 42 } else { at + 27 };
    }
    if !label.is_empty() {
        let lines = label.split_once('\n');
        if let Some((a, b)) = lines {
            c.line(x, 3, w - x - 12, a, 14, 600, fg);
            c.line(x, h - 26, w - x - 12, b, 14, 400, t.dim);
        } else {
            c.text(
                rect(
                    x,
                    0,
                    (w - x
                        - if left {
                            8
                        } else if ico {
                            6
                        } else {
                            0
                        })
                    .max(1),
                    h,
                ),
                label,
                if h == 52 && primary {
                    17
                } else if k == 11 {
                    13
                } else {
                    14
                },
                if active || primary || !left { 600 } else { 450 },
                fg,
                DT_SINGLELINE | DT_VCENTER | if left || ico { DT_LEFT } else { DT_CENTER },
            );
        }
    }
    if let Some(surface) = c.surface.take() {
        if !surface.finish() {
            refresh(d.hwndItem)
        }
    }
    if active && !nav && t.paper == t.soft {
        let b = CreateSolidBrush(rgb(t.ink));
        FrameRect(dc, &d.rcItem, b);
        DeleteObject(b);
    }
    if d.itemState & ODS_FOCUS != 0 {
        let r = rect(2, 2, w - 4, h - 4);
        let b = CreateSolidBrush(rgb(if primary { t.paper } else { t.brand }));
        FrameRect(dc, &r, b);
        DeleteObject(b);
    }
    RestoreDC(dc, saved);
}
struct Page<'a> {
    a: &'a mut App,
    c: &'a Canvas,
    t: Theme,
    w: i32,
    h: i32,
    x: i32,
    r: i32,
    ids: Vec<usize>,
}
unsafe fn place(h: HWND, r: RECT) {
    let mut old = RECT::default();
    GetWindowRect(h, &mut old);
    MapWindowPoints(null_mut(), GetParent(h), (&mut old as *mut RECT).cast(), 2);
    if old.left != r.left || old.top != r.top || old.right != r.right || old.bottom != r.bottom {
        SetWindowPos(
            h,
            null_mut(),
            r.left,
            r.top,
            (r.right - r.left).max(1),
            (r.bottom - r.top).max(1),
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
        refresh(h);
    }
    if GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE == 0 {
        show(h, true)
    }
}
impl Page<'_> {
    unsafe fn b(
        &mut self,
        id: i32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: &str,
        ico: &str,
        style: i32,
    ) {
        let mut b = GetDlgItem(self.a.main, id);
        if b.is_null() {
            b = CreateWindowExW(
                0,
                w!("BUTTON"),
                w!(""),
                WS_CHILD | WS_TABSTOP | WS_CLIPSIBLINGS | BS_OWNERDRAW as u32,
                0,
                0,
                1,
                1,
                self.a.main,
                id as _,
                GetModuleHandleW(null()),
                null_mut(),
            )
        }
        let disabled = self.a.busy() && !matches!(id, 99 | 20 | 122)
            || id == 20 && self.a.busy() && self.a.stage != Live;
        let item = Item {
            label: label.into(),
            ico: ico.into(),
            style,
            t: self.t,
            disabled,
        };
        let changed = ITEMS.with(|v| {
            let mut m = v.borrow_mut();
            if m.get(&(b as usize)) == Some(&item) {
                false
            } else {
                m.insert(b as usize, item);
                true
            }
        });
        if changed {
            set(b, label);
            windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow(b, (!disabled) as _);
            refresh(b)
        }
        place(b, rect(x, y, w, h));
        self.ids.push(b as usize)
    }
    unsafe fn edit(&mut self, h: HWND, r: RECT) {
        place(h, r);
        self.ids.push(h as usize)
    }
    unsafe fn rule(&self, y: i32) {
        self.c
            .pad(rect(self.x, y, self.r - self.x, 1), 0, self.t.rule)
    }
    unsafe fn label(&self, y: i32, s: &str) {
        self.c
            .line(self.x, y, self.r - self.x, s, 15, 400, self.t.dim)
    }
    unsafe fn note(&self, y: i32, s: &str) {
        self.c.text(
            rect(self.x, y, self.r - self.x, 58),
            s,
            15,
            400,
            self.t.dim,
            DT_WORDBREAK,
        )
    }
    unsafe fn heading(&self, title: &str) {
        self.c
            .line(self.x, 30, self.r - self.x - 65, title, 24, 630, self.t.ink)
    }
    unsafe fn field(&mut self, h: HWND, x: i32, y: i32, w: i32, title: &str) {
        self.c.line(x, y, w, title, 13, 600, self.t.dim);
        self.edit(h, rect(x + 3, y + 29, w - 7, 24));
        self.c.pad(
            rect(x, y + 54, w, if GetFocus() == h { 2 } else { 1 }),
            0,
            if GetFocus() == h {
                self.t.brand
            } else {
                self.t.dim
            },
        );
    }
    unsafe fn layout(&mut self) {
        let t = self.t;
        let c = self.c;
        let h = self.h;
        let w = self.w;
        c.pad(rect(-1, -1, w + 3, h + 3), 0, t.paper);
        let nav = if self.a.s.expanded || w >= 1200 && !self.a.s.collapsed {
            204
        } else if w >= 900 {
            56
        } else {
            0
        };
        if let Some(target) = &c.surface {
            target.begin_page(
                self.a.main,
                (self.a.page, self.a.s.tab, self.a.stage as u8),
                self.a.s.motion,
                nav,
            );
        }
        let full = nav > 56;
        let page = self.a.page;
        let overlay = self.a.s.expanded && w < 900;
        if nav > 0 {
            c.pad(rect(-1, -1, nav + 1, h + 3), 0, t.nav);
            c.pad(rect(nav, 0, 1, h), 0, t.rule);
            if full {
                c.line(60, 26, 90, "Svara", 22, 650, t.ink);
            }
            self.b(
                80,
                if full { 153 } else { 8 },
                24,
                40,
                40,
                if full {
                    "Collapse navigation"
                } else {
                    "Expand navigation"
                },
                "\u{e700}",
                7,
            );
            for (i, (name, ico, y)) in [
                ("Dictation", "\u{e720}", 99),
                ("History", "\u{e81c}", 145),
                ("Dictionary", "\u{e82d}", 191),
                ("Settings", "\u{e713}", h - 116),
                ("Quick guide", "\u{e897}", h - 70),
            ]
            .iter()
            .enumerate()
            {
                let sel = page == i as i32 || i == 0 && page >= 5;
                self.b(
                    10 + i as i32,
                    if full { 12 } else { 6 },
                    *y,
                    if full { 180 } else { 44 },
                    40,
                    name,
                    ico,
                    if full {
                        if sel {
                            4
                        } else {
                            3
                        }
                    } else if sel {
                        8
                    } else {
                        7
                    },
                );
            }
            if full
                && self.a.p.remember
                && !self.a.p.private
                && !self.a.p.docs.is_empty()
                && h > 610
            {
                c.line(24, 279, 150, "Recent", 13, 600, t.dim);
                for i in 0..self.a.p.docs.len().min(3) {
                    let title = self.a.p.docs[i]
                        .draft
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_owned();
                    self.b(
                        110 + i as i32,
                        12,
                        311 + 38 * i as i32,
                        180,
                        34,
                        &title,
                        "",
                        11,
                    )
                }
            }
        } else {
            self.b(80, 10, 26, 36, 36, "Open navigation", "\u{e700}", 12)
        }
        if overlay {
            self.b(80 + 40, nav + 24, 24, 130, 38, "Close menu", "\u{e711}", 0);
            return;
        }
        let width = (w - nav - if nav == 0 { 120 } else { 84 }).min(if page == 6 && w >= 1200 {
            996
        } else {
            758
        });
        self.x = nav + (w - nav - width) / 2;
        self.r = self.x + width;
        let x = self.x;
        let r = self.r;
        match page {
            0 => self.document(),
            1 | 2 => self.list(),
            3 => self.settings(),
            4 => self.guide(),
            5 => self.language(),
            6 => self.compare(),
            7 | 8 => self.more(),
            _ => {}
        }
        if page != 0 && !self.a.status.is_empty() {
            c.line(
                x,
                h - 40,
                r - x,
                &self.a.status,
                14,
                500,
                if self.a.s.failed { t.live } else { t.dim },
            );
        }
    }
    unsafe fn document(&mut self) {
        let x = self.x;
        let r = self.r;
        let w = r - x;
        let h = self.h;
        let c = self.c;
        let t = self.t;
        let compact = w < 718 || (self.a.p.lang == 1 && self.a.p.mode == 1);
        let base = h - if compact { 114 } else { 86 };
        let text = get(self.a.editor);
        let empty = text.is_empty() && self.a.s.doc.original.is_empty();
        let foot = if empty { h - 86 } else { base };
        let title = if empty {
            "New dictation".into()
        } else {
            self.a.s.doc.name()
        };
        c.line(x, 26, w - 212, &title, 23, 630, t.ink);
        self.b(78, r - 40, 24, 40, 38, "More", "\u{e712}", 12);
        if empty {
            self.b(24, r - 183, 24, 133, 38, "Import audio", "\u{e8e5}", 2)
        } else {
            self.b(21, r - 150, 24, 101, 38, "Copy", "\u{e8c8}", 1)
        }
        let d = &self.a.s.doc;
        if !empty {
            let words = text.split_whitespace().count();
            let meta = format!(
                "{}{} {}    ·    {}",
                if d.duration > 0. {
                    format!("{:.0} sec    ·    ", d.duration.max(1.))
                } else {
                    String::new()
                },
                words,
                if words == 1 { "word" } else { "words" },
                if self.a.s.original {
                    "Original · read only"
                } else if d.original.is_empty() {
                    "Draft"
                } else {
                    match d.mode {
                        1 => "Draft · Roman Hinglish",
                        2 => "Draft · Mixed script",
                        3 => "Draft · English",
                        4 => "Draft · Hindi",
                        _ => "Draft · As spoken",
                    }
                }
            );
            c.line(x, 62, w - 290, &meta, 13, 450, t.dim);
            if !d.original.is_empty() {
                self.b(
                    28,
                    r - 271,
                    68,
                    102,
                    32,
                    if self.a.s.original {
                        "Show draft"
                    } else {
                        "Original"
                    },
                    "",
                    0,
                )
            }
            if !self.a.s.original {
                self.b(22, r - 165, 68, 84, 32, "Clean up", "", 0);
                self.b(26, r - 79, 68, 79, 32, "Rewrite", "", 0);
            }
        }
        let live = self.a.stage == Live;
        let editor = self.a.editor;
        let edit_end = foot - 78;
        let top = if empty {
            let mid = x + w / 2;
            let cy = 130 + (foot - 480).max(0) / 3;
            let center = |y, label: &str, size, weight, color| {
                c.text(
                    rect(x, y, w, size + 14),
                    label,
                    size,
                    weight,
                    color,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
                )
            };
            // A still voice mark at rest, actual microphone levels while recording.
            for (i, level) in self.a.s.meter.iter().enumerate() {
                let distance = (i as f32 - 15.5).abs() / 16.;
                let wave = if live {
                    level.sqrt() * 32.
                } else {
                    (1. - distance).powf(1.4) * (9. + 22. * (i as f32 * 0.83).sin().abs())
                };
                let amp = 2 + wave as i32;
                c.pad(
                    rect(mid - 126 + i as i32 * 8, cy - amp, 5, 2 * amp),
                    2,
                    mix(
                        if live { t.live } else { t.brand },
                        t.paper,
                        distance * 0.76,
                    ),
                );
            }
            let title = match self.a.stage {
                Live => "Listening\u{2026}",
                Import => "Importing audio\u{2026}",
                _ if self.a.busy() => "Preparing your draft\u{2026}",
                _ => "What would you like to write?",
            };
            center(cy + 40, title, 28, 600, t.ink);
            let elapsed = self.a.started.elapsed().as_secs();
 let hint=format!("{} to start and stop",self.a.p.shortcut());
            let timer = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
            center(
                cy + 85,
                if live {
                    &timer
                } else if self.a.busy() {
                    "Please wait"
                } else if !self.a.connected {
                    "Connect Sarvam to dictate, or type below."
                } else if hotkey::shortcut_ready() {
                    &hint
                } else {
                    "Select Record to begin, then Stop to finish."
                },
                15,
                400,
                t.dim,
            );
            self.b(
                20,
                mid - 94,
                cy + 131,
                188,
                52,
                if live { "Stop" } else { "Record" },
                if live { "\u{e71a}" } else { "\u{e720}" },
                if live { 6 } else { 1 },
            );
            let top = cy + 242;
            c.line(
                x,
                top - 34,
                w,
                if live { "Live transcript" } else { "Type here" },
                14,
                600,
                t.dim,
            );
            c.pad(
                rect(x - 14, top - 6, w + 28, edit_end - top + 14),
                12,
                t.rule,
            );
            c.pad(
                rect(x - 13, top - 5, w + 26, edit_end - top + 12),
                11,
                t.paper,
            );
            top
        } else {
            self.rule(111);
            142
        };
        if !(empty && live) {
            self.edit(editor, rect(x, top, r - x, edit_end - top));
        }
        let (a, b) = range(editor);
        let first = text
            .encode_utf16()
            .take(a)
            .enumerate()
            .filter(|x| x.1 == 10)
            .last()
            .map_or(0, |v| v.0 + 1);
        let mut pos = POINT::default();
        SendMessageW(
            editor,
            WM_USER + 38,
            &mut pos as *mut _ as usize,
            first as isize,
        );
        let y = top + pos.y;
        if !empty && y >= top && y < edit_end {
            c.pad(rect(x - 17, y + 5, 3, 22), 1, t.brand)
        }
        let sy = foot - 52;
        if self.a.busy() {
            let progress = if self.a.stage == Import {
                let name = self
                    .a
                    .s
                    .import_path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .unwrap_or_default()
                    .to_string_lossy();
                if self.a.s.seconds > 0. {
                    format!(
                        "{}   ·   {:.1} sec   ·   {}",
                        self.a.status, self.a.s.seconds, name
                    )
                } else {
                    format!("Opening {name}…")
                }
            } else {
                self.a.status.clone()
            };
            c.line(
                x,
                sy - 16,
                w - 99,
                &progress,
                15,
                600,
                if self.a.stage == Live { t.live } else { t.ink },
            );
            if self.a.stage == Live || self.a.stage == Import {
                let stable = format!("{} {}", self.a.s.stable, self.a.s.partial);
                let tail = stable
                    .chars()
                    .rev()
                    .take(72)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                let silent = self.a.s.silent.is_some_and(|i| i.elapsed().as_secs() > 3);
                if empty && live {
                    let msg = if silent {
                        "No sound detected. Check input in Settings."
                    } else if tail.trim().is_empty() {
                        "Waiting for speech..."
                    } else {
                        &tail
                    };
                    c.text(
                        rect(x, top + 4, w, edit_end - top - 4),
                        msg,
                        18,
                        400,
                        t.ink,
                        DT_WORDBREAK,
                    );
                } else {
                    c.line(
                        x,
                        sy + 10,
                        w - 115,
                        if silent {
                            "No sound detected. Check input in Settings."
                        } else {
                            &tail
                        },
                        14,
                        400,
                        t.dim,
                    );
                }
            }
            if self.a.stage == Live && self.a.s.silent.is_some_and(|v| v.elapsed().as_secs() > 3) {
                self.b(122, r - 215, sy, 120, 35, "Check input", "", 5)
            }
            self.b(99, r - 95, sy, 95, 35, "Cancel", "", 0);
        } else if self.a.s.retry {
            c.line(x, sy, w - 240, &self.a.status, 14, 500, t.live);
            if !self.a.s.partial_recovery {
                self.b(75, r - 220, sy, 78, 36, "Retry", "", 5);
            }
            if self.a.s.action == 0 {
                self.b(
                    76,
                    r - 142,
                    sy,
                    142,
                    36,
                    if self.a.s.partial_recovery {
                        "Keep partial"
                    } else {
                        "Use original"
                    },
                    "",
                    0,
                )
            } else {
                self.b(89, r - 137, sy, 137, 36, "Dismiss", "", 0)
            }
        } else if a != b && !self.a.s.original {
            c.line(x, sy, 105, "Selection", 14, 600, t.brand);
            self.b(81, x + 106, sy - 4, 152, 35, "Add to dictionary", "", 0);
            self.b(25, x + 260, sy - 4, 142, 35, "Convert selection", "", 0);
            self.b(29, r - 88, sy - 4, 88, 35, "Undo", "\u{e7a7}", 0);
        } else if let Some((_, word)) = &self.a.s.correction {
            let label = format!("Remember {word}");
            self.b(48, x, sy - 5, 235, 36, &label, "", 5);
            self.b(49, x + 239, sy - 5, 85, 36, "Dismiss", "", 0);
            self.b(29, r - 88, sy - 5, 88, 36, "Undo", "\u{e7a7}", 0);
        } else if self.a.s.failed {
            c.line(x, sy, w - 120, &self.a.status, 14, 450, t.live);
            if self.a.status.to_lowercase().contains("microphone")
                || self.a.status.contains("input")
            {
                self.b(123, r - 118, sy - 4, 118, 36, "Check input", "", 5)
            } else {
                self.b(121, r - 117, sy - 4, 117, 36, "Dismiss", "", 0);
            }
        } else if !self.a.connected {
            self.b(77, x, sy - 5, 166, 35, "Connect Sarvam", "\u{e8d7}", 5);
            c.line(
                x + 176,
                sy,
                w - 180,
                if self.a.status.is_empty() {
                    "Audio and text go to Sarvam only when you use cloud tools."
                } else {
                    &self.a.status
                },
                13,
                400,
                t.dim,
            );
        } else {
            let msg = if self.a.status == "Draft ready" {
                "New words will be added at the end."
            } else if !self.a.status.is_empty() {
                self.a.status.as_str()
            } else if empty {
                "Speech and text processed by Sarvam"
            } else {
                "New words will be added at the end."
            };
            c.line(x, sy, w - 135, msg, 14, 400, t.dim);
            self.b(73, r - 124, sy - 5, 124, 34, "Privacy", "\u{e72e}", 0)
        }
        self.rule(foot);
        let by = foot + if compact { 10 } else { 20 };
        if !empty {
            self.b(
                20,
                x,
                by,
                174,
                43,
                if live { "Stop" } else { "Continue dictation" },
                if live { "\u{e71a}" } else { "\u{e720}" },
                if live { 6 } else { 2 },
            );
            if live {
                c.line(
                    x + 186,
                    by,
                    84,
                    &format!(
                        "{:02}:{:02}",
                        self.a.started.elapsed().as_secs() / 60,
                        self.a.started.elapsed().as_secs() % 60
                    ),
                    15,
                    600,
                    t.ink,
                );
                self.meter(x + 186, by + 34, 2)
            } else {
                let binding=self.a.p.shortcut();
                c.line(
                    x + 186,
                    by + 10,
                    130,
                    if hotkey::shortcut_ready() {
                        &binding
                    } else {
                        "Shortcut busy"
                    },
                    13,
                    450,
                    t.dim,
                );
            }
        }
        let out = MODES[self.a.p.mode];
        let input = INPUTS[self.a.p.lang];
        let line = format!(
            "{}   →   {}",
            input,
            if self.a.p.mode == 0 { "As spoken" } else { out }
        );
        let lx = if empty || compact { x } else { x + 298 };
        let ly = if empty {
            foot + 22
        } else if compact {
            by + 51
        } else {
            by
        };
        self.b(
            25,
            lx,
            ly,
            if empty {
                310
            } else if compact {
                w - 181
            } else {
                w - 438
            },
            39,
            &line,
            if empty { "\u{e8c1}" } else { "" },
            if empty { 14 } else { 0 },
        );
        let mic = self
            .a
            .device()
            .split(" (")
            .next()
            .unwrap_or("Input")
            .to_owned();
        self.b(
            74,
            r - if compact { 173 } else { 140 },
            ly,
            if compact { 173 } else { 140 },
            39,
            &mic,
            "\u{e713}",
            10,
        );
    }
    unsafe fn meter(&self, x: i32, y: i32, step: i32) {
        for (i, v) in self.a.s.meter.iter().enumerate() {
            let a = (v.sqrt() * 11.) as i32;
            self.c.pad(
                rect(x + i as i32 * step, y - a, step - 1, 1 + 2 * a),
                0,
                self.t.brand,
            )
        }
    }

    unsafe fn language(&mut self) {
        let x = self.x;
        let r = self.r;
        let w = r - x;
        self.heading("Writing language");
        self.b(68, r - 90, 29, 90, 34, "Cancel", "", 0);
        self.label(86, "I speak");
        self.b(
            65,
            x + 120,
            78,
            200,
            38,
            INPUTS[self.a.s.input],
            "\u{e8c1}",
            2,
        );
        self.label(132, "Write as     /     Built-in examples · no text sent");
        for i in 0..5 {
            let y = 166 + 55 * i as i32 + if i >= 3 { 16 } else { 0 };
            let label = format!(
                "{}{}{}",
                if self.a.s.mode == i { "✓  " } else { "" },
                if i >= 3 { "Translate to " } else { "" },
                MODES[i]
            );
            let s = format!("{label}\n{}", EXAMPLES[i]);
            self.b(
                60 + i as i32,
                x,
                y,
                w,
                52,
                &s,
                "",
                if self.a.s.mode == i { 9 } else { 13 },
            );
        }
        self.rule(336);
        let y = self.h - 98;
        if GetWindowTextLengthW(self.a.editor) > 0 && !self.a.s.original && self.a.s.mode != 0 {
            let (a, b) = range(self.a.editor);
            self.b(
                67,
                x,
                y,
                222,
                40,
                if a != b {
                    "Convert selection · cloud"
                } else {
                    "Convert this draft · cloud"
                },
                "",
                0,
            );
        }
        self.b(66, r - 218, y, 218, 40, "Use for next dictation", "", 1);
    }
    unsafe fn list(&mut self) {
        let x = self.x;
        let r = self.r;
        let w = r - x;
        let history = self.a.page == 1;
        self.heading(if history { "History" } else { "Dictionary" });
        let query = get(self.a.search).to_lowercase();
        let mut rows = vec![];
        let top = if history { 173 } else { 269 };
        let count = ((self.h - top - 105) / if history { 82 } else { 56 }).clamp(2, 10) as usize;
        if history {
            self.b(
                40,
                r - 180,
                28,
                180,
                36,
                if self.a.p.remember {
                    "✓  Save history"
                } else {
                    "Save history off"
                },
                "",
                2,
            );
            self.b(
                44,
                r - 338,
                28,
                149,
                36,
                if self.a.p.private {
                    "Show previews"
                } else {
                    "Hide previews"
                },
                "",
                0,
            );
            self.field(self.a.search, x, 80, w, "Search saved drafts");
            for (i, d) in self.a.p.docs.iter().enumerate() {
                if !format!("{} {}", d.draft, d.title)
                    .to_lowercase()
                    .contains(&query)
                {
                    continue;
                }
                let title = format!(
                    "{}   ·   {}{}",
                    if self.a.p.private && d.source == "File" {
                        "Imported session".to_string()
                    } else {
                        d.title.clone()
                    },
                    d.source,
                    if d.duration > 0. {
                        format!("   ·   {:.0} sec", d.duration)
                    } else {
                        String::new()
                    }
                );
                rows.push((
                    i,
                    format!(
                        "{title}\n{}",
                        if self.a.p.private {
                            "Preview hidden"
                        } else {
                            d.draft.lines().next().unwrap_or("")
                        }
                    ),
                ));
            }
        } else {
            self.label(76,"Use preferred spellings in transcripts before rewriting. One entry per name or phrase.");
            self.field(self.a.search, x, 108, w, "Search dictionary");
            self.field(self.a.dict, x, 180, (w - 178) / 2, "Preferred spelling");
            self.field(
                self.a.variant,
                x + (w - 178) / 2 + 15,
                180,
                (w - 178) / 2,
                "Spoken variant (optional)",
            );
            self.b(
                38,
                r - 142,
                193,
                142,
                40,
                if self.a.s.selected.is_some() {
                    "Save changes"
                } else {
                    "Add spelling"
                },
                "",
                1,
            );
            for (i, (a, b)) in pairs(&self.a.p.pairs).iter().enumerate() {
                if format!("{a} {b}").to_lowercase().contains(&query) {
                    rows.push((
                        i,
                        format!(
                            "{}\n{}",
                            b,
                            if a == b {
                                "Preferred spelling".into()
                            } else {
                                format!("Spoken as {a}")
                            }
                        ),
                    ))
                }
            }
        }
        self.a.s.offset = self.a.s.offset.min(rows.len().saturating_sub(1) / count);
        let start = self.a.s.offset * count;
        self.a.s.filter.clear();
        if rows.is_empty() {
            self.label(
                top + 25,
                if !query.is_empty() {
                    "No matches."
                } else if history {
                    "No saved drafts. Audio is never stored by Svara."
                } else {
                    "No entries yet. Add a spelling above or select a name in a draft."
                },
            )
        }
        let mut cursor = top;
        let mut group = None;
        for (i, (idx, label)) in rows.iter().skip(start).take(count).enumerate() {
            if history {
                let date = &self.a.p.docs[*idx].date;
                if group.as_ref() != Some(date) {
                    self.c.line(
                        x,
                        cursor,
                        w,
                        if date.is_empty() {
                            "Earlier"
                        } else if *date == today() {
                            "Today"
                        } else {
                            date
                        },
                        13,
                        600,
                        self.t.brand,
                    );
                    cursor += 26;
                    group = Some(date.clone())
                }
            }
            self.a.s.filter.push(*idx);
            self.b(
                50 + i as i32,
                x,
                cursor,
                w,
                53,
                label,
                "",
                if !history && self.a.s.selected == Some(*idx) {
                    9
                } else {
                    10
                },
            );
            cursor += 56;
        }
        let y = self.h - 91;
        if start > 0 {
            self.b(42, r - 190, y, 90, 34, "Previous", "", 0)
        }
        if start + count < rows.len() {
            self.b(43, r - 90, y, 90, 34, "Next", "", 0)
        }
        if history && !self.a.p.docs.is_empty() {
            self.b(41, x, y, 210, 34, "Delete all saved text", "", 0)
        }
        if !history && self.a.s.selected.is_some() {
            self.b(39, x, y, 105, 34, "Delete", "", 0);
            self.b(82, x + 120, y, 110, 34, "Cancel edit", "", 0)
        }
    }
    unsafe fn settings(&mut self) {
        let x = self.x;
        let r = self.r;
        let w = r - x;
        let t = self.t;
        self.heading(if !self.a.connected && self.a.s.tab==1 {"Connect Sarvam"}else{"Settings"});
        for (i, s) in [
            "Input & shortcuts",
            "Writing & privacy",
            "Appearance & storage",
        ]
        .iter()
        .enumerate()
        {
            self.b(
                70 + i as i32,
                x + i as i32 * w / 3,
                84,
                w / 3 - 5,
                38,
                s,
                "",
                if self.a.s.tab == i { 2 } else { 0 },
            )
        }
        self.rule(135);
        match self.a.s.tab {
            0 => {
                self.label(
                    153,
                    "Input device   ·   Select to cycle through available microphones",
                );
                let name = format!(
                    "{}{}",
                    if self.a.p.device.is_empty() {
                        "Default    /    "
                    } else {
                        ""
                    },
                    self.a.device()
                );
                self.b(36, x, 188, w - 176, 39, &name, "", 2);
                self.b(
                    if self.a.s.testing { 20 } else { 47 },
                    r - 165,
                    188,
                    165,
                    39,
                    if self.a.s.testing {
                        "Stop test"
                    } else {
                        "Test microphone"
                    },
                    "",
                    if self.a.s.testing { 6 } else { 0 },
                );
                if self.a.s.testing {
                    self.meter(x + 5, 251, 6);
                    self.c.line(
                        x + 216,
                        239,
                        w - 225,
                        "Local test only · 8 seconds",
                        14,
                        400,
                        t.dim,
                    )
                } else {
                    self.label(244, if self.a.capturing {"Press a letter, digit or Space"}else if hotkey::shortcut_ready(){"Change shortcut"}else{"Shortcut busy • choose another"});
 self.b(88,r-225,235,225,35,&self.a.p.shortcut(),"",2);
                }
                let rows = [
                    (
                        "Play / Pause button",
                        if self.a.p.remote { "Enabled" } else { "Off" },
                        32,
                    ),
                    (
                        "After headset dictation",
                        if self.a.p.preview_only {
                            "Preview only"
                        } else if self.a.p.headset_type_only {
                            "Type immediately"
                        } else {
                            "Type + press Enter"
                        },
                        33,
                    ),
                    (
                        "Stop after silence",
                        ["1.8 sec", "0.65 sec", "3.2 sec", "5.2 sec", "Manual stop"]
                            [self.a.p.pause],
                        34,
                    ),
                    (
                        "Keyboard shortcut in other apps",
                        if self.a.p.shortcut_review {
                            "Preview only"
                        } else {
                            "Type immediately"
                        },
                        35,
                    ),
                    ("Floating recorder", "Try preview", 37),
                ];
                for (i, (s, v, n)) in rows.iter().enumerate() {
                    let y = 282 + i as i32 * 48;
                    self.label(y + 4, s);
                    self.b(
                        *n,
                        r - 225,
                        y,
                        225,
                        35,
                        v,
                        "",
                        if *n == 32 {
                            15 + self.a.p.remote as i32
                        } else {
                            2
                        },
                    )
                }
                self.c.line(
                    x,
                    526,
                    w,
                    "Tap once to start, again to finish. Esc cancels. Enter may send a message.",
                    13,
                    500,
                    t.dim,
                );
            }
            1 => {
                self.label(154,"1. Sign in at indus.sarvam.ai/key-management and create an API key.");
                self.note(192,"Audio goes to Sarvam while recording or importing. Cloud edits send the chosen text. Svara saves no audio. Provider terms and usage charges apply.");
                self.field(
                    self.a.key,
                    x,
                    260,
                    w - 253,
                    if cfg!(test) && self.a.connected {
                        "Test session · no real API key"
                    } else if self.a.connected {
                        "Sarvam key saved · enter a replacement"
                    } else {
                        "2. Paste your API key below and select Verify & save"
                    },
                );
                self.b(30, r - 243, 272, 147, 40, "Verify & save", "", 1);
                if self.a.connected {
                    self.b(31, r - 87, 272, 87, 40, "Remove", "", 0)
                }
                self.label(328,"Verification opens a speech session. The key is stored in Windows Credential Manager.");
                self.b(87, x, 362, 204, 36, "Get a Sarvam API key", "\u{e8a7}", 2);
                self.rule(416);
                self.label(434, "For the next recording");
                let label = format!("{}   →   {}", INPUTS[self.a.p.lang], MODES[self.a.p.mode]);
                self.b(25, x, 472, w, 43, &label, "\u{e8c1}", 9);
            }
            _ => {
                for (i, (s, v, n)) in [
                    (
                        "Appearance",
                        if self.a.s.high {
                            "Windows high contrast"
                        } else if self.a.p.dark {
                            "Dark"
                        } else {
                            "Light"
                        },
                        45,
                    ),
                    (
                        "Reduce motion",
                        if self.a.p.reduce {
                            "On"
                        } else {
                            "Follow Windows"
                        },
                        46,
                    ),
                    (
                        "Save up to 50 drafts on this PC",
                        if self.a.p.remember { "On" } else { "Off" },
                        40,
                    ),
                    (
                        "Hide previews in History",
                        if self.a.p.private { "On" } else { "Off" },
                        44,
                    ),
                ]
                .iter()
                .enumerate()
                {
                    let y = 166 + i as i32 * 57;
                    self.label(y + 6, s);
                    if *n == 45 && self.a.s.high {
                        self.c.line(r - 220, y, 220, v, 15, 500, t.ink)
                    } else {
                        self.b(
                            *n,
                            r - 220,
                            y,
                            220,
                            38,
                            v,
                            "",
                            if *n == 45 {
                                2
                            } else {
                                15 + (*v == "On") as i32
                            },
                        )
                    }
                }
                self.rule(414);
                self.label(438, "About");
                self.c.line(
                    x,
                    477,
                    w,
                    concat!(
                        "Svara   /   ",
                        env!("CARGO_PKG_VERSION"),
                        "      ·      Windows native    /    Rust"
                    ),
                    18,
                    600,
                    t.ink,
                );
                self.c.line(
                    x,
                    513,
                    w,
                    "Close the window to keep Svara in the tray. Right-click its icon to quit.",
                    14,
                    400,
                    t.dim,
                );
            }
        }
    }
    unsafe fn more(&mut self) {
        let x = self.x;
        let w = self.r - x;
        self.heading(if self.a.page == 7 {
            "Processing & privacy"
        } else {
            "More actions"
        });
        self.b(68, self.r - 82, 27, 82, 34, "Close", "", 0);
        if self.a.page == 7 {
            self.note(108,"Svara streams audio to Sarvam for recognition. Translation, Clean up and Rewrite send text to Sarvam. The microphone test runs only on your PC.");
            self.note(207,"Svara keeps no audio. Original and Draft stay in memory for this session. Optional history stores text on this PC. Replay is unavailable.");
            self.b(77, x, 331, 221, 38, "Cloud settings", "", 2);
            return;
        }
        let mut y = 104;
        for (id, s, info, show) in [
            (
                83,
                "New dictation",
                "Keep this draft in memory and start a new page.",
                true,
            ),
            (
                84,
                "Previous draft",
                "Return to the last open page.",
                !self.a.s.stack.is_empty(),
            ),
            (
                79,
                "Import audio",
                "WAV, MP3, FLAC, OGG, M4A or AAC    /    30 seconds, 12 MB",
                true,
            ),
            (
                85,
                "Translate or change script",
                "Preview English, Hindi, mixed script and Roman Hinglish.",
                true,
            ),
            (
                73,
                "Processing & privacy",
                "Check where audio and text go.",
                true,
            ),
            (
                29,
                "Undo",
                "Restore the last edit.",
                GetWindowTextLengthW(self.a.editor) > 0,
            ),
        ] {
            if show {
                self.b(id, x, y, w, 61, &format!("{s}\n{info}"), "", 13);
                y += 69;
            }
        }
    }
    unsafe fn compare(&mut self) {
        let (x, r) = (self.x, self.r);
        self.heading("Review changes");
        let side = self.w >= 1200;
        for i in 0..2 {
            let width = if side { (r - x - 32) / 2 } else { r - x };
            let y = if side {
                101
            } else {
                86 + i * (self.h - 198) / 2
            };
            let left = if side { x + i * (width + 32) } else { x };
            let height = if side {
                self.h - 260
            } else {
                (self.h - 198) / 2 - 50
            };
            self.c.line(
                left,
                y,
                width,
                if i == 0 {
                    "−   Before"
                } else {
                    "+   Proposed"
                },
                16,
                600,
                if i == 0 { self.t.dim } else { self.t.brand },
            );
            let h = self.a.comparison[i as usize];
            self.edit(h, rect(left, y + 36, width, height));
        }
        self.b(68, r - 240, self.h - 100, 111, 40, "Discard", "", 0);
        self.b(69, r - 118, self.h - 100, 118, 40, "Apply", "", 1);
    }
    unsafe fn guide(&mut self) {
        self.heading("Quick guide");
        let guide_hint=format!("{} starts and stops. Esc cancels.",self.a.p.shortcut());
        let shortcut = if hotkey::shortcut_ready() {
            guide_hint.as_str()
        } else {
            "The shortcut is busy. Select Record and Stop instead. New words go to the end."
        };
        for(i,(a,b))in[("01    Speak naturally",shortcut),("02    Choose the writing", "Use the language control below your draft. Roman Hinglish changes script. English translates and structures your message."),("03    Correct a name","Select a word, type its replacement and choose Remember to save the spelling. Ctrl + Z restores your last edit."),("04    Compare versions","Clean up removes fillers such as ‘um’. Rewrite can turn tasks into a numbered list. Apply only after comparing. Original stays unchanged."),("05    Use a headset","Focus an empty field and tap Play / Pause. Stop speaking or tap again to finish. Esc cancels. Check Input & shortcuts before using automatic Enter.")].iter().enumerate(){
 let y=87+i as i32*94;self.c.line(self.x,y,self.r-self.x,a,17,600,self.t.ink);self.note(y+32,b)
 }
    }
}

thread_local! {
 static MOTION:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static FADE:RefCell<Option<(usize,usize,Instant)>>=const{RefCell::new(None)};
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let mut out = 0;
    for shift in [0, 8, 16] {
        let x = ((a >> shift) & 255) as f32;
        let y = ((b >> shift) & 255) as f32;
        out |= ((x + (y - x) * t).round() as u32) << shift;
    }
    out
}
pub unsafe fn hover(main: HWND, old: HWND, new: HWND) {
    if !MOTION.with(|m| m.get()) {
        return;
    }
    let pair = ITEMS.with(|v| {
        let v = v.borrow();
        let f = |h: HWND| {
            if v.contains_key(&(h as usize)) {
                h as usize
            } else {
                0
            }
        };
        (f(old), f(new))
    });
    if pair != (0, 0) {
        FADE.with(|f| f.replace(Some((pair.0, pair.1, Instant::now()))));
        SetTimer(main, 2, 16, None);
    }
}
pub unsafe fn animate_hover(main: HWND) {
    FADE.with(|f| {
        let mut fade = f.borrow_mut();
        if let Some((a, b, start)) = *fade {
            for h in [a, b] {
                if h != 0 {
                    refresh(h as HWND)
                }
            }
            if start.elapsed().as_millis() >= 145 {
                *fade = None;
                KillTimer(main, 2);
            }
        }
    });
}
