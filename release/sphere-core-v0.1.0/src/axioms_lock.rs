use sha2::{Sha256, Digest};

pub fn freeze(axioms:&str)->String{
  let mut h=Sha256::new();
  h.update(axioms.as_bytes());
  format!("{:x}", h.finalize())
}
