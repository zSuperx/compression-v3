pub mod bwtpart;
pub mod bwt;
pub mod huff;
pub mod mtf;
pub mod rle;
use strum::{EnumString, FromRepr};

#[derive(Debug, Copy, Clone, EnumString, FromRepr)]
#[strum(ascii_case_insensitive)]
#[repr(usize)]
pub enum Codec {
    Rle = 1,
    Mtf,
    Bwt,
    PBwt,
    Huff,
}

impl Codec {
    pub fn functions(&self) -> (fn(&[u8]) -> Vec<u8>, fn(&[u8]) -> Vec<u8>) {
        use Codec::*;
        match self {
            Rle => (rle::encode, rle::decode),
            Mtf => (mtf::encode, mtf::decode),
            Bwt => (bwt::encode, bwt::decode),
            PBwt => (bwtpart::encode, bwtpart::decode),
            Huff => (huff::encode, huff::decode),
        }
    }
}
