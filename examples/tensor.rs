use nervus::tensor::Tensor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Make a 2d tensor with 2 rows and 3 columns
    let tensor = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3])?;

    // Display tensor information
    println!("Data: {:?}", tensor.data());
    println!("Shape: {:?}", tensor.shape());
    println!("Dimensions: {}", tensor.ndim());
    println!("Elements: {}", tensor.numel());

    // Access individual elements
    println!("Element [0, 0]: {}", tensor.get(&[0, 0])?);
    println!("Element [0, 2]: {}", tensor.get(&[0, 2])?);
    println!("Element [1, 1]: {}", tensor.get(&[1, 1])?);
    println!("Element [1, 2]: {}", tensor.get(&[1, 2])?);

    Ok(())
}
