//! TIFF images decode to the pixels JasperReports draws for them (the reference pixels next to
//! each file were taken from a PDF of JasperReports 7.1.1, which reads TIFF with Java's image
//! I/O), and broken or hostile files are refused instead of crashing.

use ferroreport::image::{ImageStore, Pixels};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/tiff")
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(dir().join(name)).unwrap()
}

/// The pixels of a TIFF as RGBA.
fn rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let img = ImageStore::new().load_bytes(bytes).unwrap();
    let Pixels::Raw { samples, gray, alpha } = &img.pixels else { panic!("not decoded to pixels") };
    let mut out = Vec::new();
    for i in 0..(img.width * img.height) as usize {
        if *gray {
            out.extend_from_slice(&[samples[i]; 3]);
        } else {
            out.extend_from_slice(&samples[i * 3..i * 3 + 3]);
        }
        out.push(alpha.as_ref().map_or(255, |a| a[i]));
    }
    (img.width, img.height, out)
}

#[test]
fn tiffs_decode_to_the_pixels_jasperreports_draws() {
    let names = [
        // 1-bit CCITT Group 4, as scans of documents and signatures are kept.
        "bilevel-g4",
        "cmyk",
        // 8-bit gray, Deflate; 16-bit gray; 8-bit gray where 0 is white.
        "gray-deflate",
        "gray16",
        "white-is-zero",
        // The first page of two.
        "multipage",
        // Palettes of 8 bits (LZW) and 4 bits, little- and big-endian.
        "palette-lzw",
        "palette4",
        "palette-msb",
        "rgb-lzw",
        // Alpha, said to be alpha and not said to be anything.
        "rgba-packbits",
        "rgba-unspecified",
        // Tiles, with each color in its own plane.
        "tiled-planar",
        "ycbcr-jpeg",
    ];
    for name in names {
        let (w, h, ours) = rgba(&read(&format!("{name}.tif")));
        let expected = read(&format!("{name}.rgba"));
        assert_eq!((w, h), (24, 16), "{name}");
        // JPEG decoders round differently by a few levels.
        let tolerance = if name.contains("jpeg") { 3 } else { 0 };
        for (i, (a, b)) in ours.iter().zip(&expected).enumerate() {
            assert!(a.abs_diff(*b) <= tolerance, "{name}: pixel {}, channel {}: {a} instead of {b}", i / 4, i % 4);
        }
    }
}

#[test]
fn bigtiff_reads_as_classic_tiff() {
    let (_, _, ours) = rgba(&read("palette-bigtiff.tif"));
    assert_eq!(ours, read("palette-lzw.rgba"));
}

#[test]
fn fax_tiffs_decode_to_the_pixels_jasperreports_draws() {
    // CCITT modified Huffman runs (compression 2) and Group 3 (compression 3), which the tiff
    // crate does not read: JasperReports draws every one of them as fax.png (160×40, with runs
    // longer than 64 pixels).
    let names = [
        "ccitt-rle",
        // One-dimensional coding; bytes filled from the least significant bit; 0 bits white.
        "g3-1d",
        "g3-1d-lsb",
        "g3-1d-white-is-zero",
        // Two-dimensional coding; with end-of-line codes ending on a byte; in strips of 7 rows.
        "g3-2d",
        "g3-2d-aligned",
        "g3-2d-strips",
    ];
    let (_, _, expected) = rgba(&read("fax.png"));
    for name in names {
        let (w, h, ours) = rgba(&read(&format!("{name}.tif")));
        assert_eq!((w, h), (160, 40), "{name}");
        assert!(ours == expected, "{name}: other pixels than JasperReports draws");
    }
}

#[test]
fn old_style_jpeg_tiffs_decode_to_the_pixels_jasperreports_draws() {
    // Compression 6: one JPEG stream for the whole image (YCbCr 4:2:0, and gray), and strips of
    // scan data with the tables in the directory (24×32 in two strips).
    for (name, size) in [("ojpeg-interchange", (24, 16)), ("ojpeg-gray", (24, 16)), ("ojpeg-tables", (24, 32))] {
        let (w, h, ours) = rgba(&read(&format!("{name}.tif")));
        let expected = read(&format!("{name}.rgba"));
        assert_eq!((w, h), size, "{name}");
        assert_eq!(ours.len(), expected.len(), "{name}");
        // JPEG decoders round differently by a few levels, and fill in the colors stored at half
        // the size differently where they change sharply at the image's edge (4 samples of the
        // tables file, by up to 16 levels).
        let mut far = 0;
        for (i, (a, b)) in ours.iter().zip(&expected).enumerate() {
            assert!(a.abs_diff(*b) <= 16, "{name}: pixel {}, channel {}: {a} instead of {b}", i / 4, i % 4);
            far += usize::from(a.abs_diff(*b) > 3);
        }
        assert!(far <= 4, "{name}: {far} samples more than 3 levels away");
    }
}

/// Panics of the decoder, caught or not.
static PANICS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn broken_tiffs_are_refused() {
    // ferroreport turns a panic of the TIFF decoder into an error; the files here must not
    // need that.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        PANICS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        default(info);
    }));
    for name in [
        "rgb-lzw",
        "palette-lzw",
        "bilevel-g4",
        "ycbcr-jpeg",
        "tiled-planar",
        "tiled-planar-overhang",
        "lzw-tiled-gray16",
        "lzw-tiled-planar-predictor",
        "lzw-tiled-float-predictor",
        "palette-bigtiff",
        "ccitt-rle",
        "g3-2d-strips",
        "ojpeg-tables",
        "ojpeg-interchange",
    ] {
        let bytes = read(&format!("{name}.tif"));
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
                let at = 4 + seed as usize % (b.len() - 4);
                b[at] = (seed >> 8) as u8;
            }
            let _ = ImageStore::new().load_bytes(&b);
        }
    }
    assert_eq!(PANICS.load(std::sync::atomic::Ordering::SeqCst), 0, "the TIFF decoder panicked");
}

#[test]
fn planar_tiles_that_overhang_the_image() {
    // 24×20 pixels in tiles of 16×16, each color in its own plane: the bottom tiles of every
    // plane hold rows below the image (the tiff crate, 0.11, stops on an assertion reading the
    // whole image of such files).
    // 8-bit RGB, and 16-bit RGB with alpha (both Deflate).
    for name in ["tiled-planar-overhang", "tiled-planar16-overhang"] {
        let (w, h, ours) = rgba(&read(&format!("{name}.tif")));
        assert_eq!((w, h), (24, 20), "{name}");
        assert_eq!(ours, read(&format!("{name}.rgba")), "{name}");
    }
}

#[test]
fn lzw_tiles_decode_to_the_pixels_jasperreports_draws() {
    // 24×20 pixels in LZW tiles of 16×16 that overhang the image's right and bottom edges. The
    // tiff crate (0.11.3) decompresses such tiles a row at a time, and its LZW decoder (weezl
    // 0.1.12) stopped in the middle of some of them: every file here was refused with "no lzw
    // end code found".
    let names = [
        // 16-bit gray; with the predictor of horizontal differences (JasperReports refuses
        // 16-bit samples with it: the reference is that of the same samples without one).
        "lzw-tiled-gray16",
        "lzw-tiled-gray16-predictor",
        // 8-bit gray with the predictor; 2-bit gray; a palette of 4 bits.
        "lzw-tiled-gray-predictor",
        "lzw-tiled-gray2",
        "lzw-tiled-palette4",
        // 8-bit RGB with alpha, each in its own plane, with the predictor.
        "lzw-tiled-planar-predictor",
        // 16-bit RGB, big-endian.
        "lzw-tiled-rgb16-msb",
        // 32-bit floating-point RGB in planes, with the floating-point predictor (which
        // JasperReports refuses: the reference is that of the same samples without it).
        "lzw-tiled-float-predictor",
    ];
    for name in names {
        let (w, h, ours) = rgba(&read(&format!("{name}.tif")));
        assert_eq!((w, h), (24, 20), "{name}");
        assert!(ours == read(&format!("{name}.rgba")), "{name}: other pixels than JasperReports draws");
    }
}

/// A little-endian TIFF with one image: its directory entries (tag, type, count, value) and
/// then `data`, which starts at the offset given.
fn tiff(entries: &[(u16, u16, u32, u32)], data: &[u8]) -> (Vec<u8>, u32) {
    let mut out = b"II*\0".to_vec();
    out.extend_from_slice(&8u32.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    let data_at = 8 + 2 + 12 * entries.len() as u32 + 4;
    for &(tag, kind, count, value) in entries {
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        let value = if value == u32::MAX { data_at } else { value };
        if kind == 3 && count == 1 {
            out.extend_from_slice(&(value as u16).to_le_bytes());
            out.extend_from_slice(&[0, 0]);
        } else {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(data);
    (out, data_at)
}

#[test]
fn refuses_tiffs_claiming_huge_sizes() {
    // 60000×60000 gray pixels in a file of a few bytes.
    let (bytes, _) = tiff(
        &[
            (256, 4, 1, 60_000),
            (257, 4, 1, 60_000),
            (258, 3, 1, 8),
            (259, 3, 1, 1),
            (262, 3, 1, 1),
            (273, 4, 1, u32::MAX),
            (277, 3, 1, 1),
            (278, 4, 1, 60_000),
            (279, 4, 1, 64),
        ],
        &[0; 64],
    );
    let err = ImageStore::new().load_bytes(&bytes).unwrap_err().to_string();
    assert!(err.contains("allowed"), "{err}");
}

#[test]
fn refuses_a_palette_without_its_colors() {
    // A 4×1 palette image of 8 bits whose color map has 3 entries instead of 3 × 256.
    let (bytes, _) = tiff(
        &[
            (256, 4, 1, 4),
            (257, 4, 1, 1),
            (258, 3, 1, 8),
            (259, 3, 1, 1),
            (262, 3, 1, 3),
            (273, 4, 1, u32::MAX),
            (277, 3, 1, 1),
            (278, 4, 1, 1),
            (279, 4, 1, 4),
            (320, 3, 3, u32::MAX),
        ],
        &[0, 1, 2, 3, 0, 0, 0, 0],
    );
    assert!(ImageStore::new().load_bytes(&bytes).is_err());
}
