fn main() {
    println!("cargo:rerun-if-changed=../cat-app/cat.ico");
    println!("cargo:rerun-if-changed=cat.rc");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let res_path = format!("{out_dir}/cat.res");
    let status = std::process::Command::new("rc.exe")
        .args(["/nologo", "/fo", &res_path, "cat.rc"])
        .status()
        .expect("rc.exe must be available in MSVC environment");
    assert!(status.success(), "rc.exe failed");
    println!("cargo:rustc-link-arg-bins={res_path}");
}
