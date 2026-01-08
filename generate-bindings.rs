use std::process::Command;

fn main() {
    // Use uniffi from dependencies to generate bindings
    println!("Generating Swift bindings...");
    
    uniffi::uniffi_bindgen_main(
        &["generate", "src/soltid.udl", "--language", "swift", "--out-dir", "target/bindings"]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
    ).expect("Failed to generate bindings");
    
    println!("✅ Swift bindings generated in target/bindings/");
}
