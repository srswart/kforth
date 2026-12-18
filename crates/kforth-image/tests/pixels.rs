use kforth_image::Image;

#[test]
fn quadrants_and_filters_have_known_bytes() {
    let mut sample = Image::sample();
    let points = [(0, 0), (128, 0), (0, 128), (255, 255)];
    let reds = |img: &Image| points.map(|(x, y)| img.red(x, y).unwrap());
    assert_eq!(reds(&sample), [255, 0, 0, 255]);
    sample.grayscale();
    assert_eq!(reds(&sample), [77, 149, 29, 255]);
    sample.invert();
    assert_eq!(reds(&sample), [178, 106, 226, 0]);
}

#[test]
fn non_square_indexing_and_straight_alpha() {
    let mut image = Image::new(1, 2, vec![255, 0, 0, 0, 0, 128, 0, 7]).unwrap();
    assert_eq!(image.red(0, 1), Ok(0));
    for (x, y) in [(-1, 0), (1, 0), (0, 2), (0, -1), (0, i32::MAX)] {
        assert!(image.red(x, y).is_err());
    }
    image.grayscale();
    image.invert();
    assert_eq!(image.pixels(), &[178, 178, 178, 0, 180, 180, 180, 7]);
}

#[test]
fn dimensions_and_length_must_match() {
    for (w, h, n) in [
        (0, 1, 0),
        (1, 0, 0),
        (1025, 1, 0),
        (1, 1025, 0),
        (usize::MAX, usize::MAX, 4),
        (1, 1, 3),
        (1, 1, 5),
    ] {
        assert!(Image::new(w, h, vec![0; n]).is_err());
    }
    assert_eq!(Image::byte_len(1024, 1024), Ok(4 * 1024 * 1024));
}
