use rand::{RngCore, rng};

/// Generates a random access key of the specified length.
///
/// # Returns
///
/// A `String` containing the generated access key.
pub(crate) fn generate_access_key() -> String {
    generate_key(20)
}

/// Generates a random secret key of the specified length.
///
/// # Returns
///
/// A `String` containing the generated secret key.
pub(crate) fn generate_secret_key() -> String {
    generate_key(40)
}

fn generate_key(length: usize) -> String {
    let mut bytes = vec![0u8; length];
    rng().fill_bytes(&mut bytes);

    hex::encode(bytes)
}
