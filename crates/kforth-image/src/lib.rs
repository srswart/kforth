// This file also builds as a private module inside generated image programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Image {
    pub const SAMPLE_SIZE: usize = 256;
    pub const QUADRANTS: [[u8; 4]; 4] = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255; 4],
    ];
    pub const GRAY_WEIGHTS: [u32; 3] = [77, 150, 29];
    pub const MAX_EDGE: usize = 1024;

    pub fn byte_len(width: usize, height: usize) -> Result<usize, &'static str> {
        let valid = 1..=Self::MAX_EDGE;
        if !valid.contains(&width) || !valid.contains(&height) {
            return Err("image dimensions must be between 1 and 1024");
        }
        width
            .checked_mul(height)
            .and_then(|n| n.checked_mul(4))
            .ok_or("image size overflow")
    }

    /// Takes ownership of tightly packed row-major RGBA8 with straight alpha.
    pub fn new(width: usize, height: usize, pixels: Vec<u8>) -> Result<Self, &'static str> {
        if Self::byte_len(width, height)? != pixels.len() {
            return Err("RGBA byte length does not match image dimensions");
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn sample() -> Self {
        let size = Self::SAMPLE_SIZE;
        let mut pixels = Vec::with_capacity(size * size * 4);
        for y in 0..size {
            for x in 0..size {
                let quadrant = usize::from(y >= size / 2) * 2 + usize::from(x >= size / 2);
                pixels.extend_from_slice(&Self::QUADRANTS[quadrant]);
            }
        }
        Self {
            width: size,
            height: size,
            pixels,
        }
    }

    pub fn width(&self) -> i32 {
        self.width as i32
    }
    pub fn height(&self) -> i32 {
        self.height as i32
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn red(&self, x: i32, y: i32) -> Result<i32, &'static str> {
        if !(0..self.width()).contains(&x) || !(0..self.height()).contains(&y) {
            return Err("pixel coordinates out of bounds");
        }
        Ok(self.pixels[(y as usize * self.width + x as usize) * 4].into())
    }

    pub fn grayscale(&mut self) {
        let [red, green, blue] = Self::GRAY_WEIGHTS;
        for rgba in self.pixels.as_chunks_mut::<4>().0 {
            let gray = (red * u32::from(rgba[0])
                + green * u32::from(rgba[1])
                + blue * u32::from(rgba[2])
                + 128)
                >> 8;
            rgba[..3].fill(gray as u8);
        }
    }

    pub fn invert(&mut self) {
        for rgba in self.pixels.as_chunks_mut::<4>().0 {
            for byte in &mut rgba[..3] {
                *byte = 255 - *byte;
            }
        }
    }
}
