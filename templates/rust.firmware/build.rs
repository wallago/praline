//! Hands ESP-IDF's link arguments and `cfg`s to the crate. A no-op on the
//! host, where the ESP-IDF isn't built.

fn main() {
    embuild::espidf::sysenv::output();
}
