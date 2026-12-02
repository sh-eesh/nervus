use nervus::tensor::Tensor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Make a 2d tensor
    let tensor = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3])?;

    // Display tensor information
    println!("Data: {:?}", tensor.data());
    println!("Shape: {:?}", tensor.shape());
    println!("Dimensions: {}", tensor.ndim());
    println!("Elements: {}", tensor.numel());

    Ok(())
}
