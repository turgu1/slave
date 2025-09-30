fn main() {
    // Emit linker search path for ESP32 variants
    println!("cargo:rerun-if-changed=build.rs");

    // Determine which ESP32 variant is being built
    #[cfg(feature = "esp32")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32c2")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32c3")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32c6")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32h2")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32s2")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");

    #[cfg(feature = "esp32s3")]
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}
