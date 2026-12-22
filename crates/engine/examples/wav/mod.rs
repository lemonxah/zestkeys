use std::io::Write;

pub fn save(path: &str, sr: u32, l: &[f32], r: &[f32]) {
    let bytes = (l.len() * 8) as u32;
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    w.write_all(b"RIFF").unwrap();
    w.write_all(&(36 + bytes).to_le_bytes()).unwrap();
    w.write_all(b"WAVEfmt ").unwrap();
    w.write_all(&16u32.to_le_bytes()).unwrap();
    w.write_all(&3u16.to_le_bytes()).unwrap();
    w.write_all(&2u16.to_le_bytes()).unwrap();
    w.write_all(&sr.to_le_bytes()).unwrap();
    w.write_all(&(sr * 8).to_le_bytes()).unwrap();
    w.write_all(&8u16.to_le_bytes()).unwrap();
    w.write_all(&32u16.to_le_bytes()).unwrap();
    w.write_all(b"data").unwrap();
    w.write_all(&bytes.to_le_bytes()).unwrap();
    for (a, b) in l.iter().zip(r) {
        w.write_all(&a.to_le_bytes()).unwrap();
        w.write_all(&b.to_le_bytes()).unwrap();
    }
}
