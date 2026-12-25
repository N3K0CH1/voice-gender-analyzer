fn main() {
    println!("cargo:rerun-if-changed=ui");
    slint_build::compile("ui/app.slint").expect("Failed to compile shared vga-ui Slint UI");
}
