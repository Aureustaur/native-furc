//! Furcadia avatar color palette, gradient LUT builder, color-code parser,
//! and FOX5 `B == 0` green-channel pixel remapping extracted from Furcadia.exe + palette.act.

/// Decoded avatar appearance parsed from a Furcadia color string (`w...`, `t...`, `u...`, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarAppearance {
    pub fur: u8,
    pub markings: u8,
    pub hair: u8,
    pub eyes: u8,
    pub badge: u8,
    pub vest: u8,
    pub bracers: u8,
    pub cape: u8,
    pub boots: u8,
    pub trousers: u8,
    pub wings: u8,
    pub accent: u8,
    pub gender: u8,
    pub species_id: u16,
    /// Normalized cache key for the 12 color slots.
    pub color_key: [u8; 12],
}

impl Default for AvatarAppearance {
    fn default() -> Self {
        Self {
            fur: 0,
            markings: 0,
            hair: 0,
            eyes: 0,
            badge: 0,
            vest: 0,
            bracers: 0,
            cape: 0,
            boots: 0,
            trousers: 0,
            wings: 0,
            accent: 0,
            gender: 0,
            species_id: 1,
            color_key: [0; 12],
        }
    }
}

/// Updates `app` from a raw Furcadia color-code byte slice matching `Furcadia.exe` `0x406880`.
/// Returns `Some(consumed_bytes)` on success or `None` if fewer bytes than required
/// for the color header/slots are available.
///
/// Short codes (`13`-byte `'w'`, `11`-byte `'t'`, or `10`-byte legacy) update color
/// slots while leaving `app.gender` and `app.species_id` unchanged, matching `0x4069dc`.
pub fn apply_color_bytes(app: &mut AvatarAppearance, bytes: &[u8]) -> Option<usize> {
    let n = bytes.len().min(63);
    if n == 0 {
        return None;
    }

    if matches!(bytes[0], b'u' | b'v') {
        app.fur = 0;
        app.markings = 0;
        app.hair = 0;
        app.eyes = 0;
        app.badge = 0;
        app.vest = 0;
        app.bracers = 0;
        app.cape = 0;
        app.boots = 0;
        app.trousers = 0;
        app.wings = 0;
        app.accent = 0;
        app.color_key = [0; 12];
        app.gender = 0;
        app.species_id = 1;
        if n >= 3 {
            let g = (bytes[0] as i32 - 35) & 3;
            if (0..=2).contains(&g) {
                app.gender = g as u8;
            }
            let sp = (bytes[1] as i32 - 35) + 1;
            if sp >= 0 {
                app.species_id = sp as u16;
            }
            return Some(3);
        }
        return Some(0);
    }

    let (offset, num_slots, mut pos) = match bytes[0] {
        b'w' => (35i32, 12usize, 1usize),
        b't' => (35i32, 10usize, 1usize),
        _ => (32i32, 10usize, 0usize),
    };

    if n - pos < num_slots {
        return None;
    }

    let mut slots = app.color_key;
    for i in 0..num_slots {
        let val = bytes[pos + i] as i32 - offset;
        if val >= 0 {
            slots[i] = val as u8;
        }
    }
    for slot in &mut slots[num_slots..] {
        *slot = 0;
    }
    pos += num_slots;

    app.fur = slots[0];
    app.markings = slots[1];
    app.hair = slots[2];
    app.eyes = slots[3];
    app.badge = slots[4];
    app.vest = slots[5];
    app.bracers = slots[6];
    app.cape = slots[7];
    app.boots = slots[8];
    app.trousers = slots[9];
    app.wings = slots[10];
    app.accent = slots[11];
    app.color_key = slots;

    if pos + 3 <= n {
        let g = (bytes[pos] as i32 - offset) & 3;
        if (0..=2).contains(&g) {
            app.gender = g as u8;
        }
        if bytes[0] == b'w' {
            let lo = bytes[pos + 1] as i32 - offset;
            let hi = bytes[pos + 2] as i32 - offset;
            let sp = hi * 220 + lo;
            if sp >= 0 {
                app.species_id = sp as u16;
            }
        } else {
            let sp = (bytes[pos + 1] as i32 - offset) + 1;
            if sp >= 0 {
                app.species_id = sp as u16;
            }
        }
        pos += 3;
    }

    Some(pos)
}

/// Parses a raw Furcadia color-code byte slice, returning `(AvatarAppearance, consumed_bytes)`.
pub fn parse_color_bytes_with_len(bytes: &[u8]) -> Option<(AvatarAppearance, usize)> {
    let mut app = AvatarAppearance::default();
    let len = apply_color_bytes(&mut app, bytes)?;
    Some((app, len))
}

/// Parses a raw Furcadia color-code byte slice (`"w..."`, `"t..."`, `"u..."`, etc.).
/// Falls back to copying available prefix bytes if the slice is shorter than a full record.
pub fn parse_color_bytes(bytes: &[u8]) -> AvatarAppearance {
    if let Some((app, _)) = parse_color_bytes_with_len(bytes) {
        return app;
    }
    let mut app = AvatarAppearance::default();
    if bytes.is_empty() {
        return app;
    }
    let mut slots = [0u8; 12];
    let (offset, start, max_slots) = match bytes[0] {
        b'w' => (35u8, 1usize, 12usize),
        b't' => (35u8, 1usize, 10usize),
        _ => (32u8, 0usize, 10usize),
    };
    for (i, slot) in slots[..max_slots].iter_mut().enumerate() {
        if let Some(&ch) = bytes.get(start + i) {
            *slot = ch.saturating_sub(offset);
        }
    }
    app.fur = slots[0];
    app.markings = slots[1];
    app.hair = slots[2];
    app.eyes = slots[3];
    app.badge = slots[4];
    app.vest = slots[5];
    app.bracers = slots[6];
    app.cape = slots[7];
    app.boots = slots[8];
    app.trousers = slots[9];
    app.wings = slots[10];
    app.accent = slots[11];
    app.color_key = slots;
    app
}

/// Returns the number of bytes `Furcadia.exe` `0x406880` consumes from `bytes`.
pub fn color_code_byte_len(bytes: &[u8]) -> usize {
    parse_color_bytes_with_len(bytes).map(|(_, len)| len).unwrap_or(0)
}

/// Windows-1252 byte for a character, used to undo a CP1252 -> UTF-8 round trip.
fn cp1252_byte(ch: char) -> Option<u8> {
    let code = ch as u32;
    if code < 0x80 || (0xA0..=0xFF).contains(&code) {
        return Some(code as u8);
    }
    let byte = match ch {
        '\u{20AC}' => 0x80,
        '\u{201A}' => 0x82,
        '\u{0192}' => 0x83,
        '\u{201E}' => 0x84,
        '\u{2026}' => 0x85,
        '\u{2020}' => 0x86,
        '\u{2021}' => 0x87,
        '\u{02C6}' => 0x88,
        '\u{2030}' => 0x89,
        '\u{0160}' => 0x8A,
        '\u{2039}' => 0x8B,
        '\u{0152}' => 0x8C,
        '\u{017D}' => 0x8E,
        '\u{2018}' => 0x91,
        '\u{2019}' => 0x92,
        '\u{201C}' => 0x93,
        '\u{201D}' => 0x94,
        '\u{2022}' => 0x95,
        '\u{2013}' => 0x96,
        '\u{2014}' => 0x97,
        '\u{02DC}' => 0x98,
        '\u{2122}' => 0x99,
        '\u{0161}' => 0x9A,
        '\u{203A}' => 0x9B,
        '\u{0153}' => 0x9C,
        '\u{017E}' => 0x9E,
        '\u{0178}' => 0x9F,
        _ => return None,
    };
    Some(byte)
}

/// Undoes a Windows-1252 -> UTF-8 round trip that corrupted a stored color code.
///
/// A client that treated a color code as CP1252 text and wrote it back as UTF-8 turns every
/// byte above `0x7F` into that code page's character (Human's species byte `0x83` becomes
/// U+0192, i.e. `0xC6 0x92`), which then decodes as a huge Digo species. Only codes that are
/// valid UTF-8 *and* contain a CP1252-only character are repaired, so genuine high bytes — which
/// are never valid UTF-8 on their own — are left untouched.
pub fn repair_color_code_mojibake(bytes: &[u8]) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return bytes.to_vec();
    };
    if text.is_ascii() {
        return bytes.to_vec();
    }
    let mut repaired = Vec::with_capacity(bytes.len());
    let mut cp1252_only = false;
    for ch in text.chars() {
        let Some(byte) = cp1252_byte(ch) else {
            return bytes.to_vec();
        };
        if (0x80..=0x9F).contains(&byte) {
            cp1252_only = true;
        }
        repaired.push(byte);
    }
    if cp1252_only && repaired.len() < bytes.len() {
        repaired
    } else {
        bytes.to_vec()
    }
}

/// Parse a raw Furcadia color code (e.g. `"w..."`, `"t..."`, `"u..."`).
/// Matches `0x406880` in Furcadia.exe:
/// - `'w'`: offset 35 (`'#'`), 12 color slots, gender (`& 3`), 2-byte Base220 species ID (`16` bytes full / `13` bytes color-only).
/// - `'t'`: offset 35 (`'#'`), 10 color slots, gender (`& 3`), 1-byte species + 1 (`14` bytes full / `11` bytes color-only).
/// - `'u'` / `'v'`: reset slots + default gender/species (`3` bytes if `len >= 3`, else `0`).
/// - other: offset 32 (`' '`), 10 color slots (`13` bytes full / `10` bytes color-only).
pub fn parse_color_code(raw: &str) -> AvatarAppearance {
    parse_color_bytes(raw.as_bytes())
}

/// Remap target 256-entry RGB gradient LUTs indexed by green channel `G`.
pub struct RemapLuts {
    /// Mapped LUT per green channel `0..=47` (`None` -> grayscale fallback `[R, R, R]`).
    pub channels: [Option<[[u8; 3]; 256]>; 48],
}

impl RemapLuts {
    /// Build LUTs matching `0x52906a..0x5291f3` from decoded appearance.
    pub fn from_appearance(app: &AvatarAppearance) -> Self {
        let fur_lut = |idx: u8| -> [[u8; 3]; 256] {
            let i = if (idx as usize) < FUR_COLORS.len() { idx as usize } else { 0 };
            build_8stop_lut(&FUR_COLORS[i])
        };
        let hair_lut = |idx: u8| -> [[u8; 3]; 256] {
            let i = if (idx as usize) < HAIR_COLORS.len() { idx as usize } else { 0 };
            build_8stop_lut(&HAIR_COLORS[i])
        };
        let clothes_lut = |idx: u8| -> [[u8; 3]; 256] {
            let i = if (idx as usize) < CLOTHES_COLORS.len() { idx as usize } else { 0 };
            build_8stop_lut(&CLOTHES_COLORS[i])
        };
        let eye_lut = |idx: u8| -> [[u8; 3]; 256] {
            let i = if (idx as usize) < EYE_INDICES.len() { idx as usize } else { 0 };
            let pal_idx = EYE_INDICES[i] as usize;
            let mid = if pal_idx == 0 { [0, 0, 0] } else { MASTER_PALETTE[pal_idx] };
            build_3stop_lut(mid)
        };
        let badge_lut = |idx: u8| -> [[u8; 3]; 256] {
            let i = if (idx as usize) < BADGE_INDICES.len() { idx as usize } else { 0 };
            let pal_idx = BADGE_INDICES[i] as usize;
            let mid = if pal_idx == 0 { [0, 0, 0] } else { MASTER_PALETTE[pal_idx] };
            build_3stop_lut(mid)
        };

        let mut channels: [Option<[[u8; 3]; 256]>; 48] = std::array::from_fn(|_| None);
        // Channel mapping verbatim from 0x52908c..0x5291f3:
        channels[15] = Some(fur_lut(app.fur));          // Fur      -> G=15 (0x8c)
        channels[4] = Some(fur_lut(app.markings));      // Markings -> G=4  (0x60)
        channels[13] = Some(hair_lut(app.hair));        // Hair     -> G=13 (0x84)
        channels[3] = Some(eye_lut(app.eyes));          // Eyes     -> G=3  (0x5c)
        channels[1] = Some(badge_lut(app.badge));       // Badge    -> G=1  (0x54)
        channels[6] = Some(clothes_lut(app.vest));      // Vest     -> G=6  (0x68)
        channels[9] = Some(clothes_lut(app.bracers));   // Bracers  -> G=9  (0x74)
        channels[2] = Some(clothes_lut(app.cape));      // Cape     -> G=2  (0x58)
        channels[14] = Some(clothes_lut(app.boots));    // Boots    -> G=14 (0x88)
        channels[12] = Some(clothes_lut(app.trousers)); // Trousers -> G=12 (0x80)
        channels[10] = Some(fur_lut(app.wings));        // Wings    -> G=10 (0x78)
        channels[7] = Some(clothes_lut(app.accent));    // Accent   -> G=7  (0x6c)

        // FOX5 defines three remap bands that blend between appearance slots. Each channel
        // is one step farther toward the destination color, with the last channel reaching it.
        let fur = fur_lut(app.fur);
        let markings = fur_lut(app.markings);
        let hair = hair_lut(app.hair);
        for step in 1..=8 {
            channels[15 + step] = Some(blend_luts(&fur, &markings, step, 8));
            channels[23 + step] = Some(blend_luts(&fur, &hair, step, 8));
        }
        for step in 1..=16 {
            channels[31 + step] = Some(blend_luts(&markings, &hair, step, 16));
        }
        Self { channels }
    }

    /// Apply Furcadia's `0x529300..0x529403` pixel color remapping to decoded RGBA pixels.
    /// Pixels with `B == 0` and `A != 0` are remapped via `G` channel (`R` is shade `0..=255`).
    pub fn apply_rgba(&self, rgba: &[u8]) -> Vec<u8> {
        let mut out = rgba.to_vec();
        for px in out.as_chunks_mut::<4>().0 {
            let r = px[0];
            let g = px[1];
            let b = px[2];
            let a = px[3];
            if r == 0 && g == 0 && b == 1 {
                px[0] = 0;
                px[1] = 0;
                px[2] = 0;
            } else if b == 0 && a != 0 {
                if g == 255 {
                    px[0] = 0;
                    px[1] = 0;
                    px[2] = 0;
                } else if let Some(Some(lut)) = self.channels.get(g as usize) {
                    let rgb = lut[r as usize];
                    px[0] = rgb[0];
                    px[1] = rgb[1];
                    px[2] = rgb[2];
                } else {
                    px[0] = r;
                    px[1] = r;
                    px[2] = r;
                }
            }
        }
        out
    }
}

fn blend_luts(
    from: &[[u8; 3]; 256],
    to: &[[u8; 3]; 256],
    step: usize,
    steps: usize,
) -> [[u8; 3]; 256] {
    let mut blended = [[0u8; 3]; 256];
    for shade in 0..256 {
        for channel in 0..3 {
            let a = from[shade][channel] as usize;
            let b = to[shade][channel] as usize;
            blended[shade][channel] = ((a * (steps - step) + b * step + steps / 2) / steps) as u8;
        }
    }
    blended
}

fn build_8stop_lut(stops8: &[[u8; 3]; 8]) -> [[u8; 3]; 256] {
    let dark = [
        ((stops8[7][0] as u16 * 4) / 7) as u8,
        ((stops8[7][1] as u16 * 4) / 7) as u8,
        ((stops8[7][2] as u16 * 4) / 7) as u8,
    ];
    let bright = [
        (((stops8[0][0] as u16 + 0x33) * 5) / 6).min(255) as u8,
        (((stops8[0][1] as u16 + 0x33) * 5) / 6).min(255) as u8,
        (((stops8[0][2] as u16 + 0x33) * 5) / 6).min(255) as u8,
    ];
    let pts: [(usize, [u8; 3]); 10] = [
        (0x00, dark),
        (0x18, stops8[7]),
        (0x30, stops8[6]),
        (0x48, stops8[5]),
        (0x60, stops8[4]),
        (0x78, stops8[3]),
        (0x90, stops8[2]),
        (0xa8, stops8[1]),
        (0xc0, stops8[0]),
        (0xff, bright),
    ];
    interpolate_stops(&pts)
}

fn build_3stop_lut(mid: [u8; 3]) -> [[u8; 3]; 256] {
    let pts: [(usize, [u8; 3]); 3] = [(0x00, [0, 0, 0]), (0x80, mid), (0xff, [255, 255, 255])];
    interpolate_stops(&pts)
}

fn interpolate_stops(pts: &[(usize, [u8; 3])]) -> [[u8; 3]; 256] {
    let mut lut = [[0u8; 3]; 256];
    for seg in pts.windows(2) {
        let (x0, c0) = seg[0];
        let (x1, c1) = seg[1];
        if x1 <= x0 {
            continue;
        }
        let span = (x1 - x0) as f64;
        let dr = (c1[0] as f64 - c0[0] as f64) / span;
        let dg = (c1[1] as f64 - c0[1] as f64) / span;
        let db = (c1[2] as f64 - c0[2] as f64) / span;
        for step in 0..=(x1 - x0) {
            let x = x0 + step;
            let f = step as f64;
            lut[x] = [
                (c0[0] as f64 + dr * f).clamp(0.0, 255.0) as u8,
                (c0[1] as f64 + dg * f).clamp(0.0, 255.0) as u8,
                (c0[2] as f64 + db * f).clamp(0.0, 255.0) as u8,
            ];
        }
    }
    lut
}

pub(crate) const MASTER_PALETTE: [[u8; 3]; 256] = [
    [0, 0, 0],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [255, 55, 55],
    [227, 39, 39],
    [199, 23, 23],
    [171, 11, 11],
    [143, 7, 7],
    [99, 0, 0],
    [231, 211, 215],
    [211, 163, 175],
    [191, 123, 135],
    [171, 91, 103],
    [151, 59, 75],
    [131, 35, 47],
    [115, 15, 27],
    [95, 0, 11],
    [171, 111, 79],
    [163, 107, 79],
    [155, 103, 79],
    [147, 95, 79],
    [143, 95, 79],
    [135, 91, 75],
    [127, 87, 75],
    [123, 83, 75],
    [255, 227, 207],
    [247, 195, 155],
    [243, 163, 107],
    [235, 135, 63],
    [211, 111, 39],
    [187, 91, 23],
    [163, 71, 7],
    [139, 55, 0],
    [219, 183, 163],
    [211, 171, 147],
    [207, 163, 135],
    [203, 151, 123],
    [195, 143, 111],
    [191, 135, 99],
    [187, 127, 87],
    [183, 119, 79],
    [255, 251, 235],
    [251, 235, 183],
    [247, 223, 135],
    [243, 215, 91],
    [219, 187, 71],
    [199, 159, 51],
    [175, 135, 39],
    [155, 111, 27],
    [175, 151, 79],
    [159, 139, 63],
    [147, 127, 51],
    [135, 115, 39],
    [119, 107, 27],
    [107, 95, 19],
    [95, 83, 11],
    [83, 75, 7],
    [163, 223, 131],
    [143, 203, 107],
    [123, 183, 83],
    [107, 163, 63],
    [95, 143, 47],
    [79, 123, 31],
    [67, 103, 19],
    [55, 83, 11],
    [131, 195, 115],
    [111, 175, 91],
    [95, 155, 67],
    [79, 139, 47],
    [63, 119, 31],
    [51, 99, 19],
    [43, 83, 11],
    [39, 71, 7],
    [235, 243, 255],
    [183, 203, 231],
    [143, 171, 207],
    [103, 139, 187],
    [71, 111, 163],
    [43, 87, 143],
    [23, 67, 119],
    [7, 51, 99],
    [231, 235, 255],
    [219, 223, 247],
    [199, 203, 231],
    [179, 187, 219],
    [163, 171, 207],
    [143, 151, 187],
    [123, 131, 167],
    [103, 115, 151],
    [251, 211, 255],
    [235, 187, 235],
    [215, 163, 207],
    [195, 143, 183],
    [179, 123, 159],
    [159, 103, 135],
    [139, 87, 111],
    [123, 71, 91],
    [239, 231, 243],
    [231, 219, 235],
    [207, 191, 215],
    [183, 163, 195],
    [163, 135, 175],
    [143, 111, 155],
    [123, 91, 135],
    [103, 71, 115],
    [235, 235, 255],
    [203, 199, 239],
    [175, 171, 223],
    [151, 143, 207],
    [135, 115, 191],
    [115, 95, 175],
    [103, 71, 159],
    [91, 55, 147],
    [255, 255, 255],
    [235, 243, 231],
    [219, 231, 211],
    [203, 219, 191],
    [187, 207, 171],
    [171, 195, 155],
    [155, 183, 139],
    [143, 175, 123],
    [255, 175, 195],
    [239, 127, 159],
    [227, 79, 127],
    [211, 39, 103],
    [199, 7, 83],
    [171, 7, 71],
    [143, 11, 63],
    [111, 7, 47],
    [255, 251, 175],
    [243, 239, 159],
    [227, 231, 147],
    [211, 219, 135],
    [199, 207, 127],
    [183, 195, 115],
    [167, 183, 103],
    [155, 171, 95],
    [247, 231, 231],
    [235, 207, 207],
    [219, 187, 187],
    [207, 167, 167],
    [195, 151, 151],
    [183, 135, 135],
    [171, 119, 119],
    [159, 103, 103],
    [147, 87, 87],
    [135, 75, 75],
    [123, 63, 63],
    [111, 51, 51],
    [99, 43, 43],
    [87, 31, 31],
    [75, 23, 23],
    [63, 19, 19],
    [243, 239, 247],
    [227, 219, 235],
    [211, 199, 223],
    [195, 179, 215],
    [179, 163, 203],
    [167, 147, 195],
    [151, 131, 183],
    [135, 115, 171],
    [123, 103, 163],
    [111, 91, 151],
    [99, 79, 143],
    [83, 67, 131],
    [71, 55, 119],
    [63, 47, 111],
    [51, 39, 99],
    [43, 31, 91],
    [255, 251, 223],
    [239, 235, 203],
    [227, 223, 187],
    [215, 207, 171],
    [203, 195, 155],
    [191, 179, 139],
    [179, 167, 127],
    [167, 155, 115],
    [155, 143, 99],
    [139, 127, 87],
    [127, 115, 75],
    [115, 103, 67],
    [103, 91, 55],
    [91, 79, 47],
    [79, 67, 39],
    [67, 55, 31],
    [247, 247, 247],
    [231, 227, 227],
    [219, 211, 211],
    [203, 195, 195],
    [191, 179, 179],
    [175, 167, 167],
    [163, 151, 151],
    [147, 135, 135],
    [135, 123, 123],
    [119, 107, 107],
    [107, 95, 95],
    [91, 79, 79],
    [79, 67, 67],
    [63, 55, 55],
    [51, 43, 43],
    [23, 19, 19],
    [255, 255, 255],
    [243, 239, 235],
    [231, 223, 219],
    [219, 211, 207],
    [207, 195, 191],
    [195, 183, 179],
    [183, 171, 167],
    [171, 159, 155],
    [159, 147, 139],
    [147, 135, 127],
    [135, 123, 115],
    [123, 111, 103],
    [115, 103, 95],
    [103, 91, 83],
    [91, 79, 71],
    [83, 71, 63],
    [235, 215, 243],
    [207, 167, 223],
    [183, 127, 203],
    [163, 91, 183],
    [147, 63, 167],
    [127, 35, 147],
    [111, 15, 127],
    [95, 0, 111],
    [139, 191, 243],
    [119, 147, 247],
    [103, 99, 255],
    [75, 71, 227],
    [47, 47, 199],
    [27, 27, 175],
    [11, 11, 147],
    [0, 0, 123],
    [255, 95, 27],
    [255, 239, 7],
    [151, 215, 11],
    [0, 135, 71],
    [0, 135, 139],
    [19, 95, 255],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [0, 247, 55],
    [103, 83, 0],
];

const FUR_COLORS: [[[u8; 3]; 8]; 25] = [
    [[147, 135, 135], [135, 123, 123], [119, 107, 107], [107, 95, 95], [91, 79, 79], [79, 67, 67], [63, 55, 55], [51, 43, 43]],
    [[219, 223, 247], [199, 203, 231], [179, 187, 219], [163, 171, 207], [141, 147, 189], [123, 127, 175], [109, 108, 165], [70, 53, 135]],
    [[85, 73, 73], [79, 67, 67], [63, 55, 55], [57, 49, 49], [51, 43, 43], [38, 32, 32], [23, 19, 19], [16, 13, 13]],
    [[159, 147, 139], [147, 135, 127], [135, 123, 115], [123, 111, 103], [115, 103, 95], [103, 91, 83], [91, 79, 71], [83, 71, 63]],
    [[155, 143, 99], [139, 127, 87], [127, 115, 75], [115, 103, 67], [103, 91, 55], [91, 79, 47], [79, 67, 39], [67, 55, 31]],
    [[147, 87, 87], [135, 75, 75], [123, 63, 63], [111, 51, 51], [99, 43, 43], [87, 31, 31], [75, 23, 23], [63, 19, 19]],
    [[239, 231, 243], [231, 219, 235], [207, 191, 215], [183, 163, 195], [163, 135, 175], [143, 111, 155], [123, 91, 135], [103, 71, 115]],
    [[251, 211, 255], [235, 187, 235], [215, 163, 207], [195, 143, 183], [179, 123, 159], [159, 103, 135], [139, 87, 111], [123, 71, 91]],
    [[253, 171, 93], [255, 155, 75], [255, 137, 52], [233, 118, 34], [211, 111, 39], [187, 91, 23], [163, 71, 7], [139, 55, 0]],
    [[231, 211, 215], [211, 163, 175], [191, 123, 135], [171, 91, 103], [151, 59, 75], [131, 35, 47], [115, 15, 27], [95, 0, 11]],
    [[219, 183, 163], [207, 163, 135], [195, 143, 111], [183, 119, 79], [163, 107, 79], [143, 95, 79], [135, 75, 75], [124, 64, 64]],
    [[219, 187, 187], [207, 167, 167], [183, 135, 135], [171, 119, 119], [159, 103, 103], [147, 87, 87], [135, 75, 75], [111, 51, 51]],
    [[247, 195, 155], [243, 163, 107], [235, 135, 63], [215, 105, 37], [203, 79, 29], [183, 54, 22], [165, 49, 19], [145, 46, 55]],
    [[239, 235, 203], [227, 223, 187], [215, 207, 171], [207, 185, 161], [199, 173, 151], [189, 157, 141], [179, 143, 131], [167, 124, 115]],
    [[255, 245, 217], [251, 235, 183], [247, 223, 135], [243, 215, 91], [229, 193, 45], [199, 153, 33], [175, 129, 17], [161, 110, 10]],
    [[131, 195, 115], [111, 175, 91], [95, 155, 67], [79, 139, 47], [63, 119, 31], [51, 99, 19], [43, 83, 11], [39, 71, 7]],
    [[255, 175, 195], [239, 127, 159], [227, 79, 127], [211, 39, 103], [199, 7, 83], [171, 7, 71], [143, 11, 63], [111, 7, 47]],
    [[243, 225, 221], [229, 205, 197], [217, 189, 181], [189, 151, 139], [169, 127, 115], [145, 97, 83], [123, 77, 63], [109, 62, 49]],
    [[155, 213, 243], [115, 183, 219], [93, 157, 197], [80, 139, 187], [71, 119, 163], [43, 87, 143], [23, 67, 119], [7, 51, 99]],
    [[217, 147, 245], [193, 110, 227], [171, 79, 205], [159, 65, 185], [143, 44, 165], [127, 35, 147], [111, 15, 127], [95, 0, 111]],
    [[255, 78, 69], [255, 55, 55], [227, 39, 39], [215, 30, 30], [199, 23, 23], [171, 11, 11], [143, 7, 7], [99, 0, 0]],
    [[255, 255, 255], [247, 247, 247], [243, 239, 235], [231, 227, 227], [219, 211, 211], [195, 183, 179], [159, 147, 139], [123, 111, 103]],
    [[211, 199, 223], [179, 163, 203], [151, 131, 183], [123, 103, 163], [99, 79, 143], [83, 67, 131], [63, 47, 111], [43, 31, 91]],
    [[203, 195, 195], [191, 179, 179], [175, 167, 167], [163, 151, 151], [147, 135, 135], [135, 123, 123], [119, 107, 107], [107, 95, 95]],
    [[139, 191, 243], [119, 147, 247], [103, 99, 255], [75, 71, 227], [47, 47, 199], [27, 27, 175], [11, 11, 147], [0, 0, 123]],
];

const HAIR_COLORS: [[[u8; 3]; 8]; 45] = [
    [[199, 23, 23], [171, 11, 11], [143, 7, 7], [122, 4, 4], [99, 0, 0], [63, 19, 19], [52, 16, 16], [46, 14, 14]],
    [[255, 55, 55], [227, 39, 39], [199, 23, 23], [171, 11, 11], [157, 9, 9], [143, 7, 7], [123, 8, 8], [111, 7, 7]],
    [[255, 104, 97], [253, 76, 67], [255, 55, 55], [227, 39, 39], [215, 30, 30], [197, 23, 23], [191, 19, 19], [181, 13, 13]],
    [[243, 163, 107], [235, 135, 63], [255, 95, 27], [223, 80, 5], [183, 80, 7], [163, 71, 7], [153, 65, 3], [137, 57, 1]],
    [[171, 7, 71], [143, 11, 63], [111, 7, 47], [95, 14, 36], [75, 23, 23], [63, 19, 19], [52, 13, 13], [38, 8, 8]],
    [[187, 91, 23], [163, 71, 7], [139, 55, 0], [120, 47, 15], [106, 42, 26], [95, 37, 26], [84, 29, 8], [80, 26, 0]],
    [[235, 135, 63], [211, 111, 39], [187, 91, 23], [173, 80, 14], [163, 71, 7], [147, 60, 2], [139, 55, 0], [118, 47, 0]],
    [[255, 177, 101], [255, 153, 56], [251, 135, 23], [231, 123, 31], [209, 106, 31], [197, 97, 26], [185, 89, 19], [173, 76, 8]],
    [[171, 111, 79], [155, 103, 79], [141, 87, 72], [116, 58, 53], [101, 41, 40], [91, 32, 32], [81, 17, 17], [68, 12, 12]],
    [[177, 83, 83], [161, 59, 65], [135, 27, 35], [115, 15, 27], [95, 0, 11], [86, 0, 10], [76, 0, 9], [65, 0, 8]],
    [[199, 159, 51], [175, 135, 39], [155, 111, 27], [123, 93, 18], [114, 85, 13], [104, 76, 9], [90, 65, 4], [86, 55, 1]],
    [[251, 235, 183], [247, 223, 135], [243, 215, 91], [219, 187, 71], [207, 169, 59], [199, 159, 51], [195, 149, 31], [185, 133, 19]],
    [[255, 251, 235], [255, 241, 189], [255, 235, 153], [239, 219, 147], [221, 195, 97], [205, 185, 110], [193, 175, 103], [181, 163, 96]],
    [[255, 251, 205], [253, 239, 137], [255, 239, 7], [235, 209, 42], [223, 195, 31], [209, 175, 42], [199, 159, 51], [199, 151, 21]],
    [[207, 185, 119], [191, 167, 98], [175, 151, 79], [159, 139, 63], [147, 127, 51], [137, 120, 53], [127, 113, 55], [121, 107, 53]],
    [[95, 143, 47], [79, 123, 31], [67, 103, 19], [55, 83, 11], [50, 72, 4], [52, 68, 3], [42, 56, 0], [38, 47, 0]],
    [[111, 175, 91], [95, 155, 67], [79, 139, 47], [63, 119, 31], [51, 99, 19], [46, 92, 16], [40, 83, 11], [37, 78, 9]],
    [[167, 225, 113], [135, 197, 98], [117, 179, 75], [103, 159, 53], [87, 145, 34], [79, 139, 47], [72, 131, 40], [65, 124, 34]],
    [[187, 227, 101], [173, 219, 70], [151, 215, 11], [131, 191, 61], [107, 165, 35], [102, 155, 44], [92, 147, 43], [83, 137, 39]],
    [[0, 185, 191], [0, 157, 163], [0, 135, 139], [0, 119, 123], [27, 101, 129], [23, 93, 118], [18, 83, 107], [15, 75, 97]],
    [[56, 118, 161], [32, 92, 137], [20, 70, 106], [10, 55, 87], [21, 43, 94], [27, 35, 98], [27, 25, 97], [36, 24, 81]],
    [[103, 139, 187], [71, 111, 163], [43, 87, 143], [25, 71, 129], [15, 59, 116], [7, 49, 104], [2, 41, 92], [0, 33, 75]],
    [[175, 211, 239], [149, 191, 225], [118, 167, 213], [91, 141, 189], [70, 124, 179], [62, 116, 173], [58, 100, 153], [43, 87, 143]],
    [[103, 99, 255], [19, 95, 255], [33, 71, 227], [47, 47, 199], [37, 37, 187], [27, 27, 175], [15, 15, 165], [8, 8, 147]],
    [[47, 47, 199], [27, 27, 175], [11, 11, 147], [0, 0, 123], [0, 0, 90], [0, 0, 72], [0, 0, 58], [0, 0, 45]],
    [[147, 63, 167], [127, 35, 147], [96, 26, 108], [71, 36, 77], [58, 38, 62], [46, 32, 48], [35, 26, 36], [24, 19, 25]],
    [[197, 127, 221], [177, 105, 203], [159, 72, 183], [145, 51, 167], [126, 27, 147], [111, 15, 127], [100, 7, 115], [80, 6, 92]],
    [[235, 215, 243], [207, 167, 223], [183, 127, 203], [163, 91, 183], [155, 78, 175], [147, 63, 167], [139, 56, 159], [133, 50, 153]],
    [[231, 237, 141], [199, 227, 88], [151, 215, 11], [118, 175, 50], [100, 151, 48], [84, 129, 35], [67, 111, 19], [58, 100, 12]],
    [[64, 65, 253], [57, 57, 229], [47, 47, 199], [27, 27, 175], [11, 11, 147], [0, 0, 123], [0, 0, 90], [0, 0, 72]],
    [[211, 39, 103], [199, 7, 83], [171, 7, 71], [143, 11, 63], [111, 7, 47], [97, 3, 39], [80, 0, 31], [65, 0, 25]],
    [[239, 127, 159], [233, 102, 141], [227, 79, 127], [211, 39, 103], [205, 23, 91], [191, 9, 77], [177, 7, 73], [165, 6, 68]],
    [[255, 227, 207], [253, 197, 191], [255, 171, 171], [239, 127, 159], [227, 79, 127], [221, 64, 116], [211, 39, 103], [201, 23, 89]],
    [[235, 187, 235], [215, 163, 207], [195, 143, 183], [179, 123, 159], [159, 103, 135], [139, 89, 118], [121, 77, 102], [110, 69, 92]],
    [[127, 107, 255], [108, 101, 255], [90, 86, 241], [75, 71, 227], [61, 59, 213], [47, 47, 199], [40, 40, 191], [31, 31, 183]],
    [[147, 118, 143], [126, 94, 120], [106, 80, 101], [86, 68, 68], [66, 54, 54], [54, 43, 43], [45, 36, 36], [34, 26, 26]],
    [[163, 135, 175], [143, 111, 155], [123, 91, 135], [103, 71, 115], [91, 69, 100], [82, 65, 88], [71, 62, 74], [61, 56, 63]],
    [[207, 185, 219], [183, 163, 195], [161, 131, 173], [143, 111, 155], [123, 91, 135], [103, 71, 115], [89, 58, 101], [77, 49, 88]],
    [[223, 221, 249], [203, 199, 239], [175, 171, 223], [151, 143, 207], [135, 115, 191], [119, 93, 175], [103, 71, 159], [88, 61, 133]],
    [[63, 47, 111], [51, 39, 99], [43, 31, 91], [36, 26, 77], [32, 23, 65], [23, 17, 49], [18, 14, 38], [12, 9, 25]],
    [[135, 123, 123], [107, 95, 95], [79, 67, 67], [63, 55, 55], [46, 39, 39], [34, 28, 28], [25, 20, 20], [23, 19, 19]],
    [[203, 195, 195], [175, 167, 167], [163, 151, 151], [135, 123, 123], [121, 110, 110], [107, 95, 95], [93, 81, 81], [85, 73, 73]],
    [[255, 255, 255], [243, 239, 235], [229, 221, 215], [205, 197, 187], [185, 175, 165], [159, 147, 139], [143, 129, 120], [123, 111, 103]],
    [[217, 189, 181], [189, 151, 139], [169, 127, 115], [145, 97, 83], [123, 77, 63], [109, 62, 49], [89, 46, 34], [79, 39, 28]],
    [[219, 231, 211], [201, 221, 189], [187, 207, 171], [171, 191, 153], [155, 183, 139], [143, 175, 123], [125, 153, 108], [115, 141, 99]],
];

const CLOTHES_COLORS: [[[u8; 3]; 8]; 30] = [
    [[255, 71, 67], [255, 55, 55], [227, 39, 39], [199, 23, 23], [171, 11, 11], [143, 7, 7], [99, 0, 0], [86, 0, 0]],
    [[231, 211, 215], [211, 163, 175], [191, 123, 135], [171, 91, 103], [151, 59, 75], [131, 35, 47], [115, 15, 27], [95, 0, 11]],
    [[195, 141, 112], [183, 127, 97], [171, 116, 88], [159, 106, 82], [147, 95, 79], [135, 91, 75], [123, 83, 71], [107, 72, 65]],
    [[255, 227, 207], [247, 195, 155], [243, 163, 107], [235, 135, 63], [211, 111, 39], [187, 91, 23], [163, 71, 7], [139, 55, 0]],
    [[231, 191, 167], [221, 179, 153], [213, 167, 139], [203, 151, 123], [193, 139, 105], [187, 131, 95], [177, 120, 82], [163, 111, 77]],
    [[255, 245, 217], [251, 235, 183], [247, 223, 135], [243, 215, 91], [229, 193, 45], [199, 153, 33], [175, 129, 17], [161, 110, 10]],
    [[191, 165, 86], [167, 147, 66], [149, 129, 51], [135, 114, 38], [112, 99, 14], [97, 84, 3], [84, 71, 0], [71, 63, 0]],
    [[163, 223, 131], [143, 203, 107], [123, 183, 83], [107, 163, 63], [95, 143, 47], [79, 123, 31], [67, 103, 19], [55, 83, 11]],
    [[131, 195, 115], [111, 175, 91], [95, 155, 67], [79, 139, 47], [63, 119, 31], [51, 99, 19], [43, 83, 11], [39, 71, 7]],
    [[235, 243, 255], [183, 203, 231], [143, 171, 207], [103, 139, 187], [71, 111, 163], [43, 87, 143], [23, 67, 119], [7, 51, 99]],
    [[231, 235, 255], [219, 223, 247], [199, 203, 231], [179, 187, 219], [163, 171, 207], [143, 151, 187], [123, 131, 167], [103, 115, 151]],
    [[251, 211, 255], [235, 187, 235], [215, 163, 207], [195, 143, 183], [179, 123, 159], [159, 103, 135], [139, 87, 111], [123, 71, 91]],
    [[239, 231, 243], [231, 219, 235], [207, 191, 215], [183, 163, 195], [163, 135, 175], [143, 111, 155], [123, 91, 135], [103, 71, 115]],
    [[235, 235, 255], [203, 199, 239], [175, 171, 223], [151, 143, 207], [135, 115, 191], [115, 95, 175], [103, 71, 159], [91, 55, 147]],
    [[245, 253, 239], [235, 243, 231], [219, 231, 211], [203, 219, 191], [187, 207, 171], [171, 195, 155], [155, 183, 139], [143, 175, 123]],
    [[255, 175, 195], [239, 127, 159], [227, 79, 127], [211, 39, 103], [199, 7, 83], [171, 7, 71], [143, 11, 63], [111, 7, 47]],
    [[255, 251, 175], [243, 239, 159], [227, 231, 147], [211, 219, 135], [199, 207, 127], [183, 195, 115], [167, 183, 103], [155, 171, 95]],
    [[245, 233, 229], [235, 213, 205], [217, 189, 181], [207, 175, 165], [195, 159, 147], [181, 145, 133], [165, 127, 115], [157, 112, 98]],
    [[147, 87, 87], [135, 75, 75], [123, 63, 63], [111, 51, 51], [99, 43, 43], [87, 31, 31], [75, 23, 23], [63, 19, 19]],
    [[235, 227, 243], [227, 219, 235], [211, 199, 223], [195, 179, 215], [179, 163, 203], [167, 147, 195], [151, 131, 183], [135, 115, 171]],
    [[123, 103, 163], [111, 91, 151], [99, 79, 143], [83, 67, 131], [71, 55, 119], [63, 47, 111], [51, 39, 99], [43, 31, 91]],
    [[255, 251, 223], [239, 235, 203], [227, 223, 187], [215, 207, 171], [203, 195, 155], [191, 179, 139], [179, 167, 127], [167, 155, 115]],
    [[155, 143, 99], [139, 127, 87], [127, 115, 75], [115, 103, 67], [103, 91, 55], [91, 79, 47], [79, 67, 39], [67, 55, 31]],
    [[247, 247, 247], [231, 227, 227], [219, 211, 211], [203, 195, 195], [191, 179, 179], [175, 167, 167], [163, 151, 151], [147, 135, 135]],
    [[135, 123, 123], [119, 107, 107], [107, 95, 95], [91, 79, 79], [79, 67, 67], [63, 55, 55], [51, 43, 43], [23, 19, 19]],
    [[255, 255, 255], [243, 239, 235], [231, 223, 219], [219, 211, 207], [207, 195, 191], [195, 183, 179], [183, 171, 167], [171, 159, 155]],
    [[159, 147, 139], [147, 135, 127], [135, 123, 115], [123, 111, 103], [115, 103, 95], [103, 91, 83], [91, 79, 71], [83, 71, 63]],
    [[235, 215, 243], [207, 167, 223], [183, 127, 203], [163, 91, 183], [147, 63, 167], [127, 35, 147], [111, 15, 127], [95, 0, 111]],
    [[120, 123, 251], [103, 99, 255], [75, 71, 227], [47, 47, 199], [27, 27, 175], [11, 11, 147], [0, 0, 123], [0, 0, 100]],
    [[255, 255, 255], [223, 227, 247], [213, 219, 243], [201, 205, 231], [189, 195, 225], [179, 187, 219], [173, 181, 213], [163, 171, 207]],
];

const EYE_INDICES: [u8; 30] = [23, 37, 50, 52, 67, 83, 86, 110, 185, 234, 236, 238, 243, 244, 245, 150, 153, 156, 207, 129, 10, 159, 90, 230, 240, 241, 242, 202, 127, 172];

const BADGE_INDICES: [u8; 40] = [14, 12, 10, 240, 135, 39, 37, 35, 27, 21, 55, 51, 49, 241, 56, 70, 75, 73, 242, 244, 86, 85, 83, 245, 238, 230, 228, 226, 242, 237, 133, 131, 129, 99, 235, 111, 110, 109, 115, 175];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_w_color_code_decodes_species_gender_and_slots() {
        let app = parse_color_code("w#$%&'()*+,-.#$#");
        assert_eq!(app.fur, 0);
        assert_eq!(app.markings, 1);
        assert_eq!(app.hair, 2);
        assert_eq!(app.eyes, 3);
        assert_eq!(app.accent, 11);
        assert_eq!(app.gender, 0);
        assert_eq!(app.species_id, 1);

        let app2 = parse_color_code("w############$%#");
        assert_eq!(app2.gender, 1);
        assert_eq!(app2.species_id, 2);
    }

    #[test]
    fn repair_undoes_cp1252_mojibake_color_codes() {
        // Furcen: Human (96) male whose species byte `0x83` was written back as UTF-8 `0xC6 0x92`.
        let mojibake = b"w+(F#I2&28'3'$\xc6\x92#";
        let repaired = repair_color_code_mojibake(mojibake);
        assert_eq!(repaired, b"w+(F#I2&28'3'$\x83#".to_vec());
        let app = parse_color_bytes(&repaired);
        assert_eq!((app.species_id, app.gender), (96, 1));

        // Genuine high bytes are not valid UTF-8, so a real code is never "repaired".
        let genuine = b"w+(F#I2&28'3'$\x83#";
        assert_eq!(repair_color_code_mojibake(genuine), genuine.to_vec());
        assert_eq!(
            repair_color_code_mojibake(b"w6'(6>'5/3(%3#(#"),
            b"w6'(6>'5/3(%3#(#".to_vec()
        );

        // Valid UTF-8 without a CP1252-only character is not mojibake.
        let latin1 = b"w###########$\xc3\xa9#";
        assert_eq!(repair_color_code_mojibake(latin1), latin1.to_vec());
    }

    #[test]
    fn parse_color_bytes_preserves_high_bytes_and_short_codes() {
        // 'w' with byte >= 0x80 in slot and species, followed by trailing spawn fields.
        let mut raw = vec![b'w', 0x80, b'#', b'#', b'#', b'#', b'#', b'#', b'#', b'#', b'#', b'#', b'#', b'$', 0x85, b'#'];
        raw.extend_from_slice(b"EXTRA");
        let (app, consumed) = parse_color_bytes_with_len(&raw).expect("valid w code");
        assert_eq!(consumed, 16);
        assert_eq!(app.fur, 0x80 - 35);
        assert_eq!(app.gender, 1);
        assert_eq!(app.species_id, (0x85 - 35) as u16);
        assert_eq!(color_code_byte_len(&raw), 16);

        // Short 13-byte 'w' updates colors without clobbering existing gender/species.
        let mut existing = app.clone();
        let consumed_short = apply_color_bytes(&mut existing, b"w$$$$$$$$$$$$").unwrap();
        assert_eq!(consumed_short, 13);
        assert_eq!(existing.fur, 1);
        assert_eq!(existing.accent, 1);
        assert_eq!(existing.gender, 1);
        assert_eq!(existing.species_id, (0x85 - 35) as u16);

        // 't' (14 bytes vs 11 bytes) clears wings/accent and applies species+1.
        let t_full = b"t##########$&#";
        let (t_app, t_len) = parse_color_bytes_with_len(t_full).unwrap();
        assert_eq!(t_len, 14);
        assert_eq!(t_app.wings, 0);
        assert_eq!(t_app.accent, 0);
        assert_eq!(t_app.gender, 1);
        assert_eq!(t_app.species_id, 4);
        assert_eq!(color_code_byte_len(b"t##########"), 11);
    }

    #[test]
    fn remap_applies_only_to_b_zero_nonzero_alpha() {
        let app = parse_color_code("w#$###########$#");
        let luts = RemapLuts::from_appearance(&app);
        let src = [
            100, 120, 50, 255,
            160, 15, 0, 255,
            160, 15, 0, 0,
            200, 255, 0, 255,
        ];
        let out = luts.apply_rgba(&src);
        assert_eq!(&out[0..4], &[100, 120, 50, 255]);
        assert_ne!(&out[4..8], &[160, 15, 0, 255]);
        assert_eq!(out[7], 255);
        assert_eq!(&out[8..12], &[160, 15, 0, 0]);
        assert_eq!(&out[12..16], &[0, 0, 0, 255]);
    }
}
