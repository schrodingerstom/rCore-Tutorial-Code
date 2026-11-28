//! Stride implementation.
//!
//! use u8 for stride and pass, guarantee max_stride - min_stride <= bigstride / 2 = 127
//! if 128 < ri - le, then le > ri
//! else le < ri

use core::cmp::Ordering;

/// Stride struct for comparison
#[derive(Copy, Clone, Debug)]
pub struct Stride(pub u8);

impl PartialOrd for Stride {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.0 == other.0 {
            Some(Ordering::Equal)
        } else if (self.0 < other.0 && other.0 - self.0 <= 127) || 
            (self.0 > other.0 && self.0 - other.0 > 127) {
            Some(Ordering::Less)
        } else {
            Some(Ordering::Greater)
        }
    }
}

impl PartialEq for Stride {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}