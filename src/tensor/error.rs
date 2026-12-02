use std::fmt;

/// Errors that can occur when creating a tensor
#[derive(Debug, PartialEq)]
pub enum TensorError {
    ShapeMismatch { expected: usize, actual: usize },
    ShapeOverflow,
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
        }
    }
}

// Allows TensorError to work with Rust's standard error handling
impl std::error::Error for TensorError {}
