use std::fmt;

/// Errors that can occur when creating a tensor
#[derive(Debug, PartialEq)]
pub enum TensorError {
    // The number of values don't match the tensor shape
    ShapeMismatch {
        expected: usize,
        actual: usize,
    },

    // The tensor shape exceeds the maximum support size
    ShapeOverflow,

    // The number of indices does not match the tensor dimension
    IndexDimensionMismatch {
        expected: usize,
        actual: usize,
    },

    // An index is outside the valid range of a dimension
    IndexOutOfBounds {
        dimension: usize,
        index: usize,
        size: usize,
    },
}

// Show the user what error did they encounter
impl fmt::Display for TensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TensorError::ShapeMismatch { expected, actual } => {
                write!(
                    f,
                    "Tensor shape requires {} elements, but received {}",
                    expected, actual
                )
            }

            TensorError::ShapeOverflow => {
                write!(f, "Tensor shape exceeds the maximum supported size")
            }

            TensorError::IndexDimensionMismatch { expected, actual } => {
                write!(f, "Expected {} indices, but received {}", expected, actual)
            }

            TensorError::IndexOutOfBounds {
                dimension,
                index,
                size,
            } => {
                write!(
                    f,
                    "Index {} is out of bounds for dimension {} with size {}",
                    index, dimension, size
                )
            }
        }
    }
}

// Allows TensorError to work with Rust's standard error handling
impl std::error::Error for TensorError {}
