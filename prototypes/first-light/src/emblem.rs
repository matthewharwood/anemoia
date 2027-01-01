//! The house before it exists. One pixel design for Explorer and the window.
pub fn lantern(size: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((size * size * 4) as usize);
    for j in 0..size {
        for i in 0..size {
            let x = ((i as f32 + 0.5) * 16.0 / size as f32 - 8.0).abs();
            let y = (j as f32 + 0.5) * 16.0 / size as f32;
            let cyan = [94, 221, 207, 255];
            let gold = [255, 198, 92, 255];
            let c = if x > 7.95 || x + (y - 8.).abs() > 13.5 {
                [0; 4]
            } else if (y - 10.5).abs() <= 0.5 && x < 6.9
                || (y - 12.5).abs() <= 0.5 && x < 3.8
                || (y - 14.4).abs() < 0.55 && x < 1.6
            {
                cyan
            } else if x < 5.6 && (y - 1.4 - x * 0.78).abs() < 1.05
                || (x - 3.6).abs() < 0.68 && (5.0..10.).contains(&y)
            {
                gold
            } else if x <= 1.45 && (5.8..9.5).contains(&y) {
                [255, 243, 183, 255]
            } else if y > 10. {
                [22, 72, 78, 255]
            } else {
                [20, 28, 45, 255]
            };
            buf.extend_from_slice(&c);
        }
    }
    buf
}
