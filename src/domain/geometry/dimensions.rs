use super::Orientation;

#[derive(Debug, Copy, Clone, Default)]
pub struct Dimensions {
    pub length: f32,
    pub width: f32,
    pub height: f32
}

impl Dimensions {
    #[inline]
    pub fn is_cubic(&self) -> bool {
        self.length == self.width && self.width == self.height
    }

    pub fn transposed_to(&self, orientation: Orientation) -> Self {
        let Self { length, width, height } = *self;
        match orientation {
            Orientation::LWH => Self { 
                length, 
                width, 
                height 
            },
            Orientation::LHW => Self { 
                length, 
                height, 
                width 
            },
            Orientation::WLH => Self { 
                width, 
                length, 
                height 
            },
            Orientation::WHL => Self { 
                width, 
                height, 
                length 
            },
            Orientation::HLW => Self { 
                height, 
                length, 
                width 
            },
            Orientation::HWL => Self { 
                height, 
                width, 
                length 
            },
        }
    }
}
