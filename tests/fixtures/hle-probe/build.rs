fn main() {
    println!("cargo:rustc-link-arg-cdylib=/DELAYLOAD:hyper30x-probe-delayed.dll");
    println!("cargo:rustc-link-lib=delayimp");
}
