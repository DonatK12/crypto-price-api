use rand::distributions::{Alphanumeric, DistString};
use rand::Rng;

pub fn generate_api_key() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .collect()
}
