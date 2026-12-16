fn main() {
    #[cfg(target_os = "windows")]
    println!("cargo:rustc-link-arg=/PDBALTPATH:llama-helper.pdb");
}
