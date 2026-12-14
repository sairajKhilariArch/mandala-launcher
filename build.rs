fn main() {
    // Skia (Slint's Android renderer) uses the NDK C++ runtime. The build
    // script stages a matching libc++_shared.so in an otherwise empty folder;
    // never add the NDK sysroot itself, or the linker picks bionic's static
    // libc.a instead of the API libc stubs.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        let target = std::env::var("TARGET").unwrap_or_default();
        let abi = match target.as_str() {
            "aarch64-linux-android" => "arm64-v8a",
            "armv7-linux-androideabi" => "armeabi-v7a",
            "i686-linux-android" => "x86",
            _ => "x86_64",
        };
        let runtime = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default())
            .join("target/android-runtime-libs")
            .join(abi);
        println!("cargo:rerun-if-changed={}", runtime.join("libc++_shared.so").display());
        println!("cargo:rustc-link-search=native={}", runtime.display());
        println!("cargo:rustc-link-lib=dylib=c++_shared");
    }

    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new().with_style("fluent-dark".into()),
    )
    .expect("compile the Slint UI");
}
