use super::*;
use kforth_image::Image;

impl State {
    fn sample(&mut self) -> ResultOf<u32> {
        Ok(self.owners.insert(Owner::Image(Image::sample())))
    }
    fn image(&self, id: u32) -> &Image {
        let Owner::Image(img) = self.owners.get(id) else {
            unreachable!()
        };
        img
    }
    fn image_clone(&mut self, id: u32) -> ResultOf<u32> {
        let img = self.image(id).clone();
        Ok(self.owners.insert(Owner::Image(img)))
    }
    fn width(&mut self, id: u32) -> ResultOf<u32> {
        Ok(self.image(id).width() as u32)
    }
    fn height(&mut self, id: u32) -> ResultOf<u32> {
        Ok(self.image(id).height() as u32)
    }
    fn red(&mut self, id: u32, x: u32, y: u32) -> ResultOf<u32> {
        Ok(self.image(id).red(x as i32, y as i32)? as u32)
    }
    fn grayscale(&mut self, id: u32) -> ResultOf<u32> {
        let Owner::Image(img) = self.owners.get_mut(id) else {
            unreachable!()
        };
        img.grayscale();
        Ok(id)
    }
    fn invert(&mut self, id: u32) -> ResultOf<u32> {
        let Owner::Image(img) = self.owners.get_mut(id) else {
            unreachable!()
        };
        img.invert();
        Ok(0)
    }
    fn checksum(&mut self, id: u32) -> ResultOf<u32> {
        Ok(crc32::checksum(self.owners.text(id)) as u32)
    }
}
helper!(kf_sample_v1, sample);
helper!(kf_image_clone_v1, image_clone, id);
helper!(kf_width_v1, width, id);
helper!(kf_height_v1, height, id);
helper!(kf_red_v1, red, id, x, y);
helper!(kf_grayscale_v1, grayscale, id);
helper!(kf_invert_v1, invert, id);
helper!(kf_crc32_v1, checksum, id);
