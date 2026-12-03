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

    /// Returns a read-only view of tensor's value
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Returns a read-only view of tensor's dimension
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Returns the number of dimensions in the tensor
    pub fn ndim(&self) -> usize {
        self.shape.len()
    }

    /// Retusn the number of elements in the tensor
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    // Returns the element at the given tensor coordinates
    pub fn get(&self, indicies: &[usize]) -> Result<f32, super::TensorError> {
        // Check that the number of indices matches then tensor dimensions
        if indicies.len() != self.shape.len() {
            return Err(super::TensorError::IndexDimensionMismatch {
                expected: self.shape.len(),
                actual: indicies.len(),
            });
        }

        let mut flat_index = 0;

        // Convert multidimensional coordinates into a flat vector index
        for (dimension, (&index, &size)) in indicies.iter().zip(self.shape.iter()).enumerate() {
            // Check that the index is within dimension's bound
            if index >= size {
                return Err(super::TensorError::IndexOutOfBounds {
                    dimension,
                    index,
                    size,
                });
            }

            // Calculate row-major index
            flat_index = flat_index * size + index;
        }

        Ok(self.data[flat_index])
    }
}
