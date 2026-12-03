//! Prints the udev rules of the supported devices.

fn main() {
    print!("{}", rog_rgb::catalog::udev_rules());
}
