//! Display-only fallback during resize. Never reinsert these bytes in the
//! readback queue or make the previous layout available for input.
use super::*;
use windows_sys::Win32::Foundation::{HWND, RECT};

// One padded BGRA buffer up to 3840 × 2160. The allocation is moved from
// the last successful upload. A larger window uses normal OS retention.
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MATTE: u32 = u32::from_le_bytes([7, 11, 19, 0]);
const INSET: u32 = 4;
// Once the initial fit is no longer enough, leave another 28 pixels of
// travel before the next reduction during a continuous inward drag.
const DRAG_INSET: u32 = 32;

#[derive(Default)]
pub(super) struct Preview {
    settled: Option<(Surface, Vec<u8>)>,
    shown: Option<(Surface, Fit)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fit {
    origin: UVec2,
    size: UVec2,
}
impl Fit {
    fn original(size: UVec2) -> Self {
        Self {
            origin: UVec2::ZERO,
            size,
        }
    }
    // Keep the same pixels where they are until the next size would
    // actually crop them. Fit within the shared area, so reversing a drag
    // never expands the old picture. Leave room for continued shrinking.
    fn within(self, source: UVec2, client: UVec2) -> Option<Self> {
        let reduced = self.origin != UVec2::ZERO;
        let edge = if reduced { INSET } else { 0 };
        if (self.origin + self.size + UVec2::splat(edge))
            .cmple(client)
            .all()
        {
            return Some(self);
        }
        let bounds = client.min(self.origin * 2 + self.size);
        let inset = if reduced { DRAG_INSET } else { INSET };
        Self::new(source, bounds, inset)
    }
    fn new(source: UVec2, client: UVec2, inset: u32) -> Option<Self> {
        if client.min_element() <= 2 * inset || source.min_element() == 0 {
            return None;
        }
        let space = (client - UVec2::splat(2 * inset)).as_dvec2();
        let scale = (space / source.as_dvec2()).min_element().min(1.);
        let size = (source.as_dvec2() * scale).round().as_uvec2();
        (size.min_element() > 0).then_some(Self {
            origin: (client - size) / 2,
            size,
        })
    }
    fn margins(self, client: UVec2) -> [RECT; 4] {
        let [w, h] = client.as_ivec2().to_array();
        let [x, y] = self.origin.as_ivec2().to_array();
        let [r, b] = (self.origin + self.size).as_ivec2().to_array();
        let rect = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        [
            rect(0, 0, w, y),
            rect(0, b, w, h),
            rect(0, y, x, b),
            rect(r, y, w, b),
        ]
    }
}

impl Preview {
    pub(super) fn remember(&mut self, source: Surface, rows: i32, bytes: Vec<u8>) {
        self.settled = (rows == source.size.y as i32
            && bytes.capacity() <= MAX_BYTES
            && source.accepts(bytes.len()))
        .then_some((source, bytes));
        self.shown = None;
    }
    fn pending(&mut self, frame: &Frame, client: UVec2) -> Option<(Surface, &[u8], Fit, bool)> {
        let (source, bytes) = self.settled.as_ref()?;
        let (previous, old) = self.shown.unwrap_or((*source, Fit::original(source.size)));
        if frame.visible.is_some()
            || !frame.waiting()
            || !frame.targets(client)
            || source.generation == frame.surface.generation
            || previous == frame.surface
        {
            return None;
        }
        let fit = old.within(source.size, client)?;
        self.shown = Some((frame.surface, fit));
        let redraw = fit != old;
        (redraw || client.cmpgt(previous.size).any()).then_some((*source, bytes, fit, redraw))
    }

    pub(super) fn show(&mut self, hwnd: HWND, frame: &Frame, client: UVec2) {
        let Some((source, bytes, fit, redraw)) = self.pending(frame, client) else {
            return;
        };
        if !Self::paint(hwnd, client, source, bytes, fit, redraw) {
            // A clipped or lost DC cannot be assumed to retain the picture.
            *self = Self::default();
        }
    }
    fn paint(
        hwnd: HWND,
        client: UVec2,
        source: Surface,
        bytes: &[u8],
        fit: Fit,
        redraw: bool,
    ) -> bool {
        let header = bitmap(source.stride().unwrap(), source.size.y);
        let [x, y] = fit.origin.as_ivec2().to_array();
        let [w, h] = fit.size.as_ivec2().to_array();
        // SAFETY: display runs on the window thread with the live HWND.
        // Source length and pitch were checked on the original full upload.
        // The DC is borrowed for one synchronous operation. Its stock brush
        // is never owned by us and its previous settings are restored.
        unsafe {
            let dc = GetDC(hwnd);
            if dc.is_null() {
                return false;
            }
            let saved = SaveDC(dc);
            let mut clip = RECT::default();
            let brush = GetStockObject(DC_BRUSH);
            let mut ok = false;
            if saved != 0
                && !brush.is_null()
                && GetClipBox(dc, &mut clip) == SIMPLEREGION
                && (clip.left, clip.top, clip.right, clip.bottom)
                    == (0, 0, client.x as i32, client.y as i32)
                && SetDCBrushColor(dc, MATTE) != CLR_INVALID
            {
                let ready = !redraw
                    || (SetStretchBltMode(dc, HALFTONE) != 0
                        && SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut()) != 0
                        && StretchDIBits(
                            dc,
                            x,
                            y,
                            w,
                            h,
                            0,
                            0,
                            source.size.x as i32,
                            source.size.y as i32,
                            bytes.as_ptr().cast(),
                            &header,
                            DIB_RGB_COLORS,
                            SRCCOPY,
                        ) == source.size.y as i32);
                if ready {
                    ok = true;
                    for margin in fit.margins(client) {
                        if margin.left < margin.right && margin.top < margin.bottom {
                            ok &= FillRect(dc, &margin, brush) != 0;
                        }
                    }
                }
            }
            if saved != 0 {
                ok &= RestoreDC(dc, saved) != 0;
            }
            ReleaseDC(hwnd, dc) != 0 && ok
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: UVec2 = UVec2::new(1440, 900);
    const B: UVec2 = UVec2::new(1600, 828);

    #[test]
    fn one_copy_survives_reversals_and_a_fresh_upload_ends_retention() {
        let mut f = Frame::default();
        let mut p = Preview::default();
        f.resize(A);
        f.painted(A, false);
        f.visible = Some(f.surface);
        let bytes = f.surface.stride().unwrap() * A.y as usize;
        p.remember(f.surface, 900, vec![7; bytes]);
        let mut copies = 0;
        for i in 0..42 {
            let size = match i {
                0..=9 if i % 2 == 0 => UVec2::new(1472, 900),
                10..=19 if i % 2 == 0 => B,
                20..=39 if i % 2 == 0 => UVec2::new(1473, 900),
                20..=39 => UVec2::new(1472, 900),
                40.. => B,
                _ => A,
            };
            f.resize(size);
            assert!(f.painted(size, false));
            if let Some((_, _, _, redraw)) = p.pending(&f, size) {
                copies += usize::from(redraw);
                assert_eq!(redraw, i == 10);
            }
            let placement = p.shown.unwrap().1;
            assert!((placement.origin + placement.size).cmple(size).all());
            assert_eq!(
                placement.size,
                if i < 10 { A } else { UVec2::new(1312, 820) }
            );
            assert!(p.pending(&f, size).is_none());
            assert!(f.waiting());
        }
        assert_eq!(copies, 1);
        f.visible = Some(f.surface);
        p.remember(f.surface, 828, vec![9; bytes]);
        for _ in 0..120 {
            f.resize(B);
            assert!(!f.painted(B, false));
            assert!(p.pending(&f, B).is_none());
        }
        f.resize(A);
        f.painted(A, false);
        let (source, data, _, redraw) = p.pending(&f, A).unwrap();
        assert!(redraw);
        assert_eq!(source.size, B);
        assert_eq!(data[0], 9);
    }

    #[test]
    fn a_pixel_at_a_time_limits_reductions_and_never_expands_during_reversals() {
        let mut current = Fit::original(A);
        let mut copies = 0;
        for i in (0..=800).chain((0..800).rev()) {
            let client = UVec2::new(1440 - i, 900 - 3 * i / 5);
            let next = current.within(A, client).unwrap();
            assert!((next.origin + next.size).cmple(client).all());
            assert!(next.size.cmple(current.size).all());
            if next != current {
                copies += 1;
            }
            current = next;
        }
        assert!(
            copies <= 2 + 800 / (DRAG_INSET - INSET),
            "{copies} reductions"
        );
    }

    #[test]
    fn proportional_fit_never_crops_upscales_or_leaves_part_of_the_client_uncovered() {
        assert!(Fit::new(A, UVec2::ZERO, INSET).is_none());
        assert!(Fit::new(A, UVec2::splat(2 * INSET), INSET).is_none());
        assert!(Fit::new(UVec2::ZERO, B, INSET).is_none());
        for src in [
            A,
            B,
            UVec2::new(640, 420),
            UVec2::new(3840, 2160),
            UVec2::new(1473, 900),
        ] {
            for dst in [
                A,
                B,
                UVec2::new(1472, 900),
                UVec2::new(1440, 901),
                UVec2::new(3840, 2160),
                UVec2::new(640, 420),
                UVec2::new(640, 1920),
            ] {
                let f = Fit::new(src, dst, INSET).unwrap();
                let end = f.origin + f.size;
                assert!(f.size.cmple(src).all());
                assert!(f.origin.min_element() >= INSET && (dst - end).min_element() >= INSET);
                assert!(
                    (f.origin.as_ivec2() - (dst - end).as_ivec2())
                        .abs()
                        .max_element()
                        <= 1
                );
                let proportional = (src.as_dvec2()
                    * ((dst - UVec2::splat(2 * INSET)).as_dvec2() / src.as_dvec2())
                        .min_element()
                        .min(1.))
                    - f.size.as_dvec2();
                assert!(proportional.abs().max_element() <= 0.50001);
                let regions = f.margins(dst);
                let mut area = f.size.x * f.size.y;
                for (i, r) in regions.iter().enumerate() {
                    assert!(0 <= r.left && r.left < r.right && r.right <= dst.x as i32);
                    assert!(0 <= r.top && r.top < r.bottom && r.bottom <= dst.y as i32);
                    assert!(
                        r.right <= f.origin.x as i32
                            || r.left >= end.x as i32
                            || r.bottom <= f.origin.y as i32
                            || r.top >= end.y as i32
                    );
                    for other in &regions[..i] {
                        assert!(
                            r.right <= other.left
                                || r.left >= other.right
                                || r.bottom <= other.top
                                || r.top >= other.bottom
                        );
                    }
                    area += ((r.right - r.left) * (r.bottom - r.top)) as u32;
                }
                assert_eq!(area, dst.x * dst.y);
            }
        }
    }

    #[test]
    fn only_a_complete_bounded_upload_can_supply_the_original_allocation() {
        let mut p = Preview::default();
        let source = Surface {
            size: A,
            generation: 1,
        };
        let count = source.stride().unwrap() * A.y as usize;
        let bytes = vec![7; count];
        let original = bytes.as_ptr();
        p.remember(source, A.y as i32, bytes);
        assert_eq!(p.settled.as_ref().unwrap().1.as_ptr(), original);
        for rows in [0, -1, 1, 899, 901] {
            p.remember(source, rows, vec![0; count]);
            assert!(p.settled.is_none());
        }
        p.remember(source, 900, vec![0; count - 1]);
        assert!(p.settled.is_none());
        let mut excess = Vec::with_capacity(MAX_BYTES + 1);
        excess.resize(count, 0);
        p.remember(source, 900, excess);
        assert!(p.settled.is_none());
    }

    #[test]
    fn a_preview_cannot_promote_rejected_bytes_or_release_an_old_press() {
        let mut f = Frame::default();
        let mut p = Preview::default();
        let mut world = World::new();
        f.resize(A);
        f.painted(A, false);
        let old = f.surface;
        let previous = world.spawn_empty().id();
        f.listener = Some(previous);
        let count = old.stride().unwrap() * A.y as usize;
        assert!(p.pending(&f, A).is_none());
        f.receive(previous, old, vec![37; count]);
        let (_, bytes) = f.take(A).unwrap();
        let original = bytes.as_ptr();
        p.remember(old, 900, bytes);
        f.visible = Some(old);
        f.sent = 1;
        for next in [B, A, UVec2::new(1472, 900), A] {
            f.resize(next);
            assert!(f.painted(next, true));
            let current = world.spawn_empty().id();
            f.listener = Some(current);
            assert!(f.surface.accepts(count));
            f.receive(previous, old, vec![88; count]);
            f.receive(current, old, vec![99; count]);
            assert!(f.take(next).is_none());
            assert!(p.pending(&f, UVec2::splat(1)).is_none());
            if let Some((stamp, saved, fit, redraw)) = p.pending(&f, next) {
                assert_eq!(stamp, old);
                assert_eq!(saved.as_ptr(), original);
                assert_eq!(saved[0], 37);
                assert_eq!(stamp.stride(), Some(5888));
                assert_eq!(redraw, next == B);
                assert_eq!(fit.size, UVec2::new(1312, 820));
            }
            assert_eq!(p.shown.unwrap().1.origin, UVec2::new(64, 4));
            assert!(p.pending(&f, next).is_none());
            assert!(f.waiting() && f.visible.is_none() && f.ready.is_none() && f.sent == 1);
            assert!(f.painted(next, true));
        }
        f.receive(f.listener.unwrap(), f.surface, vec![13; count]);
        assert_eq!(f.take(A).unwrap().1[0], 13);
        f.visible = Some(f.surface);
        assert!(!f.waiting());
        assert!(p.pending(&f, A).is_none());
        assert!(f.painted(A, false));
        assert!(!f.painted(A, true));
    }
}
