use nervus::tensor::Tensor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tensor = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3])?;

    println!("Tensor created successfully");

    Ok(())
}
