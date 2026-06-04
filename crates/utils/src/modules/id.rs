use rand::distr::{Distribution as _, Uniform};

use crate::prelude::*;

const LETTERS: &[u8] = b"bcdfghjkmnpqrstvwxyz";
const ALPHANUMERIC: &[u8] = b"bcdfghjkmnpqrstvwxyz23456789";

#[tracing::instrument(err)]
pub fn generate() -> Result<String> {
    let mut rng = rand::rng();
    let letter_dist = Uniform::new(0, LETTERS.len())?;
    let alphanum_dist = Uniform::new(0, ALPHANUMERIC.len())?;

    let mut result = String::with_capacity(14);

    result.push(LETTERS[letter_dist.sample(&mut rng)] as char);

    for _ in 0..3 {
        result.push(ALPHANUMERIC[alphanum_dist.sample(&mut rng)] as char);
    }

    result.push('_');

    for _ in 0..4 {
        result.push(ALPHANUMERIC[alphanum_dist.sample(&mut rng)] as char);
    }

    result.push('_');

    for _ in 0..4 {
        result.push(ALPHANUMERIC[alphanum_dist.sample(&mut rng)] as char);
    }

    Ok(result)
}
