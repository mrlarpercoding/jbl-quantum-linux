//! Embedded logo decoding, shared by the tray icon (main.rs) and the
//! in-window texture (app.rs). Previously duplicated verbatim in both files.

/// Decode the embedded logo PNG into RGBA bytes + dimensions.
pub fn decode_logo() -> (Vec<u8>, usize, usize) {
    let bytes = include_bytes!("logo.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("png info");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("buffer size")];
    let out = reader.next_frame(&mut buf).expect("png frame");
    let (w, h) = (out.width as usize, out.height as usize);
    match out.color_type {
        png::ColorType::Rgba => (buf, w, h),
        png::ColorType::Rgb => {
            let mut rgba = Vec::with_capacity(w * h * 4);
            for px in buf.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            (rgba, w, h)
        }
        other => panic!("unsupported png color type: {other:?}"),
    }
}
