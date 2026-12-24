fn main() {
    println!("cargo:rerun-if-changed=../vga-desktop/ui/app.slint");
    println!("cargo:rerun-if-changed=../vga-desktop/ui/theme.slint");
    println!("cargo:rerun-if-changed=../vga-desktop/ui/types.slint");
    println!("cargo:rerun-if-changed=../vga-desktop/ui/components.slint");
    println!("cargo:rerun-if-changed=../vga-desktop/ui/modals.slint");
    println!("cargo:rerun-if-changed=../vga-desktop/ui/views.slint");

    slint_build::compile("../vga-desktop/ui/app.slint")
        .expect("Failed to compile shared Slint UI for Android");
}
