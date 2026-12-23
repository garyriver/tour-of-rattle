#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: u32,
    pub fg: u32,
    pub bg: u32,
}

const DEF_FG: u32 = 0xd0d0d0;
const DEF_BG: u32 = 0x000000;
const BLANK: Cell = Cell { ch: 32, fg: DEF_FG, bg: DEF_BG };

const BASE16: [u32; 16] = [
    0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666, 0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xffffff,
];

fn color256(n: u32) -> u32 {
    if n < 16 {
        BASE16[n as usize]
    } else if n < 232 {
        let n = n - 16;
        let lv = |v: u32| if v == 0 { 0 } else { 55 + 40 * v };
        (lv(n / 36) << 16) | (lv((n / 6) % 6) << 8) | lv(n % 6)
    } else {
        let v = 8 + 10 * (n - 232).min(23);
        (v << 16) | (v << 8) | v
    }
}

pub struct Term {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
    pub pix: Vec<u32>,
    pub text: Vec<u32>,
    pub frames: u32,
    pub dirty: bool,
    cx: usize,
    cy: usize,
    fg: u32,
    bg: u32,
    inverse: bool,
    state: u8,
    params: [u32; 16],
    np: usize,
    private: bool,
    utf: u32,
    utf_left: u8,
    saved: (usize, usize),
    wrap_pending: bool,
    prefix: u8,
    mode: u8,
    raw: Vec<u8>,
    pub pw: usize,
    pub ph: usize,
    pub key_events: bool,
    pub reply: Vec<u8>,
}

const RAW_MAGIC: &[u8; 4] = b"HBF1";

impl Term {
    pub fn new(cols: usize, rows: usize) -> Term {
        Term {
            cols,
            rows,
            cells: vec![BLANK; cols * rows],
            pix: vec![0xff000000; cols * rows * 2],
            text: Vec::new(),
            frames: 0,
            dirty: false,
            cx: 0,
            cy: 0,
            fg: DEF_FG,
            bg: DEF_BG,
            inverse: false,
            state: 0,
            params: [0; 16],
            np: 0,
            private: false,
            utf: 0,
            utf_left: 0,
            saved: (0, 0),
            wrap_pending: false,
            prefix: 0,
            mode: 0,
            raw: Vec::new(),
            pw: cols,
            ph: rows * 2,
            key_events: false,
            reply: Vec::new(),
        }
    }

    pub fn snapshot(&mut self) {
        if !self.dirty || self.mode == 2 {
            self.dirty = false;
            return;
        }
        self.dirty = false;
        self.frames = self.frames.wrapping_add(1);
        self.text.clear();
        let cols = self.cols;
        for y in 0..self.rows {
            for x in 0..cols {
                let c = self.cells[y * cols + x];
                let (top, bot) = match c.ch {
                    0x2580 => (c.fg, c.bg),
                    0x2584 => (c.bg, c.fg),
                    0x2588 => (c.fg, c.fg),
                    32 => (c.bg, c.bg),
                    _ => {
                        self.text.extend_from_slice(&[x as u32, y as u32, c.ch, c.fg]);
                        (c.bg, c.bg)
                    }
                };
                self.pix[(2 * y) * cols + x] = rgba(top);
                self.pix[(2 * y + 1) * cols + x] = rgba(bot);
            }
        }
    }

    fn scroll(&mut self) {
        let cols = self.cols;
        self.cells.copy_within(cols.., 0);
        let n = self.cells.len();
        let blank = Cell { ch: 32, fg: self.fg, bg: self.bg };
        for c in &mut self.cells[n - cols..] {
            *c = blank;
        }
    }

    fn newline(&mut self) {
        if self.cy + 1 >= self.rows {
            self.scroll();
        } else {
            self.cy += 1;
        }
    }

    fn put(&mut self, ch: u32) {
        if self.wrap_pending {
            self.wrap_pending = false;
            self.cx = 0;
            self.newline();
        }
        let (fg, bg) = if self.inverse { (self.bg, self.fg) } else { (self.fg, self.bg) };
        let i = self.cy * self.cols + self.cx;
        self.cells[i] = Cell { ch, fg, bg };
        self.dirty = true;
        if self.cx + 1 >= self.cols {
            self.wrap_pending = true;
        } else {
            self.cx += 1;
        }
    }

    fn erase(&mut self, from: usize, to: usize) {
        let blank = Cell { ch: 32, fg: self.fg, bg: self.bg };
        let to = to.min(self.cells.len());
        for c in &mut self.cells[from.min(to)..to] {
            *c = blank;
        }
        self.dirty = true;
    }

    fn sgr(&mut self) {
        let n = self.np.max(1);
        let mut k = 0;
        while k < n {
            let p = self.params[k];
            match p {
                0 => {
                    self.fg = DEF_FG;
                    self.bg = DEF_BG;
                    self.inverse = false;
                }
                7 => self.inverse = true,
                27 => self.inverse = false,
                30..=37 => self.fg = BASE16[(p - 30) as usize],
                40..=47 => self.bg = BASE16[(p - 40) as usize],
                90..=97 => self.fg = BASE16[(p - 90 + 8) as usize],
                100..=107 => self.bg = BASE16[(p - 100 + 8) as usize],
                39 => self.fg = DEF_FG,
                49 => self.bg = DEF_BG,
                38 | 48 => {
                    let mut col = None;
                    if k + 2 < 16 && self.params[k + 1] == 5 {
                        col = Some(color256(self.params[k + 2]));
                        k += 2;
                    } else if k + 4 < 16 && self.params[k + 1] == 2 {
                        col = Some(((self.params[k + 2] & 255) << 16) | ((self.params[k + 3] & 255) << 8) | (self.params[k + 4] & 255));
                        k += 4;
                    }
                    if let Some(c) = col {
                        if p == 38 {
                            self.fg = c
                        } else {
                            self.bg = c
                        }
                    }
                }
                _ => {}
            }
            k += 1;
        }
    }

    fn csi(&mut self, cmd: u8) {
        let p0 = self.params[0] as usize;
        let p1 = self.params[1] as usize;
        let one = p0.max(1);
        self.wrap_pending = false;
        if self.prefix == b'>' || self.prefix == b'<' || self.prefix == b'=' {
            if cmd == b'u' {
                self.key_events = self.prefix != b'<' && p0 & 2 != 0;
            }
            return;
        }
        if cmd == b'n' && !self.private {
            if p0 == 6 {
                self.reply.extend_from_slice(format!("\x1b[{};{}R", self.cy + 1, self.cx + 1).as_bytes());
            } else if p0 == 5 {
                self.reply.extend_from_slice(b"\x1b[0n");
            }
            return;
        }
        if self.private {
            if (cmd == b'h' || cmd == b'l') && (p0 == 1049 || p0 == 47 || p0 == 1047) {
                if cmd == b'l' {
                    self.snapshot();
                }
                self.fg = DEF_FG;
                self.bg = DEF_BG;
                self.erase(0, usize::MAX);
                self.cx = 0;
                self.cy = 0;
                if cmd == b'l' {
                    self.dirty = false;
                }
            }
            return;
        }
        match cmd {
            b'H' | b'f' => {
                if p0 <= 1 && p1 <= 1 {
                    self.snapshot();
                }
                self.cy = one.min(self.rows) - 1;
                self.cx = p1.max(1).min(self.cols) - 1;
            }
            b'A' => self.cy = self.cy.saturating_sub(one),
            b'B' => self.cy = (self.cy + one).min(self.rows - 1),
            b'C' => self.cx = (self.cx + one).min(self.cols - 1),
            b'D' => self.cx = self.cx.saturating_sub(one),
            b'G' => self.cx = one.min(self.cols) - 1,
            b'd' => self.cy = one.min(self.rows) - 1,
            b'J' => {
                let at = self.cy * self.cols + self.cx;
                match p0 {
                    0 => self.erase(at, usize::MAX),
                    1 => self.erase(0, at + 1),
                    _ => {
                        self.snapshot();
                        self.erase(0, usize::MAX)
                    }
                }
            }
            b'K' => {
                let row = self.cy * self.cols;
                match p0 {
                    0 => self.erase(row + self.cx, row + self.cols),
                    1 => self.erase(row, row + self.cx + 1),
                    _ => self.erase(row, row + self.cols),
                }
            }
            b'm' => self.sgr(),
            b's' => self.saved = (self.cx, self.cy),
            b'u' => {
                self.cx = self.saved.0;
                self.cy = self.saved.1;
            }
            _ => {}
        }
    }

    fn feed_raw(&mut self, data: &[u8]) {
        self.raw.extend_from_slice(data);
        let mut at = 0;
        loop {
            let left = &self.raw[at..];
            if left.len() < 16 {
                break;
            }
            if &left[0..4] != RAW_MAGIC {
                at += 1;
                continue;
            }
            let w = u32::from_le_bytes(left[4..8].try_into().unwrap()) as usize;
            let h = u32::from_le_bytes(left[8..12].try_into().unwrap()) as usize;
            if w == 0 || h == 0 || w > 4096 || h > 4096 {
                at += 1;
                continue;
            }
            let need = 16 + w * h * 4;
            if left.len() < need {
                break;
            }
            if self.pix.len() != w * h {
                self.pix = vec![0xff000000; w * h];
            }
            self.pw = w;
            self.ph = h;
            for (k, c) in left[16..need].chunks_exact(4).enumerate() {
                self.pix[k] = u32::from_le_bytes([c[0], c[1], c[2], 255]);
            }
            self.text.clear();
            self.frames = self.frames.wrapping_add(1);
            at += need;
        }
        self.raw.drain(..at);
    }

    pub fn feed(&mut self, data: &[u8]) {
        if self.mode == 0 {
            self.raw.extend_from_slice(data);
            let n = self.raw.len().min(4);
            if self.raw[..n] != RAW_MAGIC[..n] {
                self.mode = 1;
                let all = core::mem::take(&mut self.raw);
                self.feed(&all);
            } else if n == 4 {
                self.mode = 2;
                let all = core::mem::take(&mut self.raw);
                self.feed_raw(&all);
            }
            return;
        }
        if self.mode == 2 {
            self.feed_raw(data);
            return;
        }
        for &b in data {
            match self.state {
                0 => {
                    if self.utf_left > 0 {
                        if b & 0xc0 == 0x80 {
                            self.utf = (self.utf << 6) | (b & 0x3f) as u32;
                            self.utf_left -= 1;
                            if self.utf_left == 0 {
                                let ch = self.utf;
                                self.put(ch);
                            }
                            continue;
                        }
                        self.utf_left = 0;
                    }
                    match b {
                        0x1b => self.state = 1,
                        b'\n' => {
                            self.wrap_pending = false;
                            self.newline();
                        }
                        b'\r' => {
                            self.wrap_pending = false;
                            self.cx = 0;
                        }
                        8 => {
                            self.wrap_pending = false;
                            self.cx = self.cx.saturating_sub(1);
                        }
                        9 => {
                            self.cx = ((self.cx / 8 + 1) * 8).min(self.cols - 1);
                        }
                        0x20..=0x7e => self.put(b as u32),
                        0xc0..=0xdf => {
                            self.utf = (b & 0x1f) as u32;
                            self.utf_left = 1;
                        }
                        0xe0..=0xef => {
                            self.utf = (b & 0x0f) as u32;
                            self.utf_left = 2;
                        }
                        0xf0..=0xf7 => {
                            self.utf = (b & 0x07) as u32;
                            self.utf_left = 3;
                        }
                        _ => {}
                    }
                }
                1 => match b {
                    b'[' => {
                        self.state = 2;
                        self.params = [0; 16];
                        self.np = 0;
                        self.private = false;
                        self.prefix = 0;
                    }
                    b']' => self.state = 3,
                    b'7' => {
                        self.saved = (self.cx, self.cy);
                        self.state = 0;
                    }
                    b'8' => {
                        self.cx = self.saved.0;
                        self.cy = self.saved.1;
                        self.state = 0;
                    }
                    b'c' => {
                        self.fg = DEF_FG;
                        self.bg = DEF_BG;
                        self.erase(0, usize::MAX);
                        self.cx = 0;
                        self.cy = 0;
                        self.state = 0;
                    }
                    b'(' | b')' => self.state = 5,
                    _ => self.state = 0,
                },
                2 => match b {
                    b'0'..=b'9' => {
                        if self.np == 0 {
                            self.np = 1;
                        }
                        let k = self.np - 1;
                        self.params[k] = self.params[k].saturating_mul(10).saturating_add((b - b'0') as u32);
                    }
                    b';' | b':' => {
                        if self.np == 0 {
                            self.np = 1;
                        }
                        if self.np < 16 {
                            self.np += 1;
                        }
                    }
                    b'?' => self.private = true,
                    b'>' | b'<' | b'=' => self.prefix = b,
                    0x20..=0x2f => {}
                    0x40..=0x7e => {
                        self.state = 0;
                        self.csi(b);
                    }
                    _ => self.state = 0,
                },
                3 => {
                    if b == 7 {
                        self.state = 0;
                    } else if b == 0x1b {
                        self.state = 4;
                    }
                }
                4 => self.state = 0,
                _ => self.state = 0,
            }
        }
    }
}

fn rgba(c: u32) -> u32 {
    0xff000000 | ((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff)
}
