/// Represents a multidimensional array of numerical values
pub struct Tensor {
    // Stores all tensor values in contiguous memory
    data: Vec<f32>,

    // Stores the size of each dimension
    shape: Vec<usize>,
}

impl Tensor {
    /// Creates a tensor with the given data and shape
    pub fn from_vec(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, super::TensorError> {
        let expected_size = shape
            .iter()
            .try_fold(1usize, |total, &dimension| total.checked_mul(dimension))
            .ok_or(super::TensorError::ShapeOverflow)?;

        if data.len() != expected_size {
            return Err(super::TensorError::ShapeMismatch {
                expected: expected_size,
                actual: data.len(),
            });
        }

        Ok(Self { data, shape })
    }
}
