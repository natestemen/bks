use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHasher, SaltString};
use argon2::Argon2;

/// Generates an argon2 hash for ADMIN_PASSWORD_HASH.
/// Usage: cargo run --bin hash_password -- <password>
fn main() {
    let password = std::env::args()
        .nth(1)
        .expect("usage: hash_password <password>");
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("failed to hash password")
        .to_string();
    println!("{hash}");
}
