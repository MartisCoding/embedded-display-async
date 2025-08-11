
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rotation {
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Rotation {
    pub const fn degree(self) -> i32 {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 90,
            Self::Deg180 => 180,
            Self::Deg270 => 270,
        }
    }
    
    pub const fn try_from_degree(mut angle: i32) -> Result<Self, InvalidAngleError> {
        if angle < 0 || angle > 270 {
            angle = angle.rem_euclid(360);
        }
        
        Ok(match angle {
            0 => Self::Deg0,
            90 => Self::Deg90,
            180 => Self::Deg180,
            270 => Self::Deg270,
            _ => return Err(InvalidAngleError),
        })
    }
    
    #[must_use]
    pub const fn rotate(self, other: Rotation) -> Self {
        match Self::try_from_degree(self.degree() + other.degree()) {
            Ok(r) => r,
            Err(_) => unreachable!(),
        }
    }
    
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Deg0 | Self::Deg180)
    }
    
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Deg90 | Self::Deg270)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvalidAngleError;


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Orientation {
    pub rotation: Rotation,
    pub mirrored: bool,
}

impl Orientation {
    pub const fn new() -> Self {
        Self {
            rotation: Rotation::Deg0,
            mirrored: false,
        }
    }
    
    #[must_use]
    pub const fn rotate(self, rotation: Rotation) -> Self {
        Self {
            rotation: self.rotation.rotate(rotation),
            mirrored: self.mirrored,
        }
    }
    
    #[must_use]
    const fn flip_horizontal_absolute(self) -> Self {
        Self {
            rotation: self.rotation,
            mirrored: !self.mirrored,
        }
    }
    
    #[must_use]
    const fn flip_vertical_absolute(self) -> Self {
        Self {
            rotation: self.rotation.rotate(Rotation::Deg180),
            mirrored: !self.mirrored,
        }
    }
    
    #[must_use]
    pub const fn flip_horizontal(self) -> Self {
        if self.rotation.is_vertical() {
            self.flip_vertical_absolute()
        } else {
            self.flip_horizontal_absolute()
        }
    }
    
    #[must_use]
    pub const fn flip_vertical(self) -> Self {
        if self.rotation.is_vertical() {
            self.flip_horizontal_absolute()
        } else {
            self.flip_vertical_absolute()
        }
    }
}

impl Default for Orientation {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemoryMapping {
    pub swap_rows_and_cols: bool,
    pub reverse_rows: bool,
    pub reverse_cols: bool,
}

impl MemoryMapping {
    pub const fn from_orientation(orientation: Orientation) -> Self {
        let (reverse_rows, reverse_cols) = match orientation.rotation {
            Rotation::Deg0 => (false, false),
            Rotation::Deg90 => (false, true),
            Rotation::Deg180 => (true, true),
            Rotation::Deg270 => (true, false),
        };
        
        Self {
            reverse_rows,
            reverse_cols: reverse_cols ^ orientation.mirrored,
            swap_rows_and_cols: orientation.rotation.is_vertical()
        }
    }
}

impl From<Orientation> for MemoryMapping {
    fn from(orientation: Orientation) -> Self {
        Self::from_orientation(orientation)
    }
}
