pub fn rgba(size: u32) -> Vec<u8> {
    let mut result = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) * 64.0 / size as f32;
            let py = (y as f32 + 0.5) * 64.0 / size as f32;
            let dx = (px - 32.0).abs();
            let dy = (py - 32.0).abs();
            let outside = (dx - 20.0).max(0.0).hypot((dy - 20.0).max(0.0)) > 10.0;
            let radius = (px - 32.0).hypot(py - 32.0);
            let upper = py < 31.0 && px > 15.0;
            let lower = py > 33.0 && px < 49.0;
            let arrow_top = px >= 44.0 && px <= 52.0 && py >= 13.0 && py <= 28.0 && (px > 48.0 || py > 24.0);
            let arrow_bottom = px >= 12.0 && px <= 20.0 && py >= 36.0 && py <= 51.0 && (px < 16.0 || py < 40.0);
            let fg = ((17.0..=23.0).contains(&radius) && (upper || lower)) || arrow_top || arrow_bottom;
            result.extend_from_slice(if outside { &[0, 0, 0, 0] } else if fg { &[220, 239, 255, 255] } else { &[25, 75, 135, 255] });
        }
    }
    result
}
