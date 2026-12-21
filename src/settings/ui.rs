pub struct Ui {
    scale: f32,
}

impl Default for Ui {
    fn default() -> Self {
        return Self { scale: 2.0 };
    }
}

impl Ui {
    pub fn get_scale(&self) -> f32 {
        return self.scale;
    }

    // Will be used in the future
    #[allow(dead_code)]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
}
