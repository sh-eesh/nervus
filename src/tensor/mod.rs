// Internal tensor modules
mod error;
mod tensor;

// Publicly expose the tensor type and its errors
pub use error::TensorError;
pub use tensor::Tensor;
