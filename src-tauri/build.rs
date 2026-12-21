#[cfg(feature = "sayr-dsp-kernel")]
use std::env;
#[cfg(feature = "sayr-dsp-kernel")]
use std::path::PathBuf;
#[cfg(feature = "sayr-dsp-kernel")]
use std::process::Command;

fn main() {
    #[cfg(feature = "sayr-dsp-kernel")]
    compile_sayr_dsp_kernel();

    tauri_build::build()
}

#[cfg(feature = "sayr-dsp-kernel")]
fn compile_sayr_dsp_kernel() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let kernel_dir = manifest_dir.join("../../sayr-studio-macos/Sources/SayrDSPKernel");
    let kernel_cpp = kernel_dir.join("SayrDSPKernel.cpp");

    println!("cargo:rerun-if-changed={}", kernel_cpp.display());
    println!(
        "cargo:rerun-if-changed={}",
        kernel_dir.join("SayrDSPKernel.h").display()
    );

    if !kernel_cpp.exists() {
        panic!(
            "Feature `sayr-dsp-kernel` ativada, mas SayrDSPKernel.cpp não foi encontrado em {}",
            kernel_cpp.display()
        );
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR ausente"));
    let obj_path = out_dir.join("sayr_dsp_kernel.o");
    let lib_path = out_dir.join("libsayr_dsp_kernel.a");

    let compiler = env::var("CXX").unwrap_or_else(|_| {
        if cfg!(target_os = "macos") {
            "clang++".to_string()
        } else {
            "c++".to_string()
        }
    });

    let mut cmd = Command::new(&compiler);
    cmd.arg("-O3")
        .arg("-std=c++20")
        .arg("-c")
        .arg(format!("-I{}", kernel_dir.display()))
        .arg(&kernel_cpp)
        .arg("-o")
        .arg(&obj_path);

    let status = cmd
        .status()
        .unwrap_or_else(|e| panic!("Falha ao executar {compiler}: {e}"));
    assert!(status.success(), "Falha na compilação C++20 de SayrDSPKernel.cpp");

    let ar_status = Command::new("ar")
        .arg("rcs")
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("Falha ao executar ar");
    assert!(ar_status.success(), "Falha ao criar libsayr_dsp_kernel.a");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=sayr_dsp_kernel");

    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=c++");
        println!("cargo:rustc-link-lib=framework=Accelerate");
    } else if cfg!(target_os = "linux") {
        println!("cargo:rustc-link-lib=stdc++");
        println!("cargo:rustc-link-lib=m");
    }
}
