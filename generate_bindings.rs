use std::path::PathBuf;

fn main() {
    let udl_file = PathBuf::from("src/soltid.udl");
    let out_dir = PathBuf::from("../Soltid/Generated");
    
    uniffi::generate_scaffolding(&udl_file).unwrap();
    
    uniffi::generate_bindings(
        &udl_file,
        None,
        vec!["swift"],
        Some(&out_dir),
        None,
        false,
    ).unwrap();
    
    println!("Swift bindings generated in {:?}", out_dir);
}
