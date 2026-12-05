#[derive(Default)]
pub struct Ui {
    scale: f32,
}

impl Ui {
    pub fn new() -> Ui {
        return Ui { scale: 2.0 };
    }

    pub fn get_scale(&self) -> f32 {
        return self.scale;
    }

    // Will be used in the future
    #[allow(dead_code)]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
}
