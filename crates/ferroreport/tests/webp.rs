//! WebP images decode to the pixels libwebp (the reference decoder, here through Python's
//! Pillow) gives for them, and broken or hostile files are refused instead of crashing.

use ferroreport::image::{ImageStore, Pixels};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/webp")
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(dir().join(name)).unwrap()
}

/// The pixels of an image as RGBA.
fn rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let img = ImageStore::new().load_bytes(bytes).unwrap();
    let Pixels::Raw { samples, gray, alpha } = &img.pixels else { panic!("not decoded to pixels") };
    assert!(!gray);
    let mut out = Vec::new();
    for i in 0..(img.width * img.height) as usize {
        out.extend_from_slice(&samples[i * 3..i * 3 + 3]);
        out.push(alpha.as_ref().map_or(255, |a| a[i]));
    }
    (img.width, img.height, out)
}

#[test]
fn webps_decode_to_the_pixels_libwebp_gives() {
    // Lossy and lossless, without and with alpha, and an animation whose first frame covers
    // part of the canvas (the rest is transparent; its second frame is not drawn).
    for name in ["lossy", "lossless", "lossy-alpha", "lossless-alpha", "animated"] {
        let (w, h, ours) = rgba(&read(&format!("{name}.webp")));
        let expected = read(&format!("{name}.rgba"));
        assert_eq!((w, h), (24, 16), "{name}");
        assert_eq!(ours.len(), expected.len(), "{name}");
        for (i, (a, b)) in ours.iter().zip(&expected).enumerate() {
            // Colors of fully transparent pixels are not drawn.
            let transparent = expected[i / 4 * 4 + 3] == 0;
            assert!(a == b || (transparent && i % 4 != 3), "{name}: pixel {}, channel {}: {a} instead of {b}", i / 4, i % 4);
        }
    }
}

#[test]
fn an_opaque_webp_has_no_alpha_channel() {
    for name in ["lossy", "lossless"] {
        let img = ImageStore::new().load_bytes(&read(&format!("{name}.webp"))).unwrap();
        let Pixels::Raw { alpha, .. } = &img.pixels else { panic!("not decoded to pixels") };
        assert!(alpha.is_none(), "{name}");
    }
}

#[test]
fn webp_reads_from_a_data_uri() {
    use base64::Engine;
    let bytes = read("lossless.webp");
    let uri = format!("data:image/webp;base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes));
    let img = ImageStore::new().load_location(&uri).unwrap();
    assert_eq!((img.width, img.height), (24, 16));
}

/// Panics of the decoder, caught or not.
static PANICS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn broken_webps_are_refused() {
    // ferroreport turns a panic of the WebP decoder into an error; the files here must not
    // need that.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        PANICS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        default(info);
    }));
    for name in ["lossy", "lossless", "lossy-alpha", "lossless-alpha", "animated"] {
        let bytes = read(&format!("{name}.webp"));
        for cut in 0..bytes.len() {
            let _ = ImageStore::new().load_bytes(&bytes[..cut]);
        }
        // Half a file: an error, not a picture.
        assert!(ImageStore::new().load_bytes(&bytes[..bytes.len() / 2]).is_err(), "{name}");
        let mut seed = 7u32;
        for _ in 0..2000 {
            let mut b = bytes.clone();
            for _ in 0..4 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                // The RIFF and WEBP signatures are kept, so the WebP decoder reads the file.
                let at = 12 + seed as usize % (b.len() - 12);
                b[at] = (seed >> 8) as u8;
            }
            let _ = ImageStore::new().load_bytes(&b);
        }
    }
    assert_eq!(PANICS.load(std::sync::atomic::Ordering::SeqCst), 0, "the WebP decoder panicked");
}

/// A WebP file holding `chunks` (fourcc and payload).
fn webp(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut body = b"WEBP".to_vec();
    for (fourcc, data) in chunks {
        body.extend_from_slice(&fourcc[..]);
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(data);
        if data.len() % 2 == 1 {
            body.push(0);
        }
    }
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

#[test]
fn refuses_webps_claiming_huge_sizes() {
    // An extended WebP whose canvas is 16 million × 16 million pixels, with a 1×1 picture.
    let picture = read("lossless.webp");
    let vp8l = &picture[20..];
    let mut vp8x = vec![0x10, 0, 0, 0];
    vp8x.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    let bytes = webp(&[(b"VP8X", &vp8x), (b"VP8L", vp8l)]);
    let err = ImageStore::new().load_bytes(&bytes).unwrap_err().to_string();
    assert!(err.contains("allowed"), "{err}");
    // A lossless picture of 16384 × 16384 pixels (268 million) in a few bytes.
    let mut header = vec![0x2F];
    header.extend_from_slice(&(0x3FFFu32 | 0x3FFF << 14).to_le_bytes());
    header.extend_from_slice(&[0; 16]);
    let err = ImageStore::new().load_bytes(&webp(&[(b"VP8L", &header)])).unwrap_err().to_string();
    assert!(err.contains("allowed"), "{err}");
}

#[test]
fn refuses_an_animation_without_frames() {
    // Says it is animated, has an ANIM chunk and no frame.
    let bytes = webp(&[(b"VP8X", &[0x02, 0, 0, 0, 23, 0, 0, 15, 0, 0]), (b"ANIM", &[0, 0, 0, 0, 0, 0])]);
    assert!(ImageStore::new().load_bytes(&bytes).is_err());
}
