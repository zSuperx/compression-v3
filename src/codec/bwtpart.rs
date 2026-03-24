use std::io::{Read, Write};

use rayon::{
    iter::{IntoParallelIterator, ParallelIterator},
    slice::ParallelSlice,
};
use rdst::{RadixKey, RadixSort};
use suffix_array::SuffixArray;
use var_io::{VarRead, VarWrite};

use crate::{codec::bwt, utils::perf};

const BLOCK_SIZE_POWER: usize = 21;

pub fn encode(input: &[u8]) -> Vec<u8> {
    let mut output = vec![];
    output.write_var_int(BLOCK_SIZE_POWER);

    let mut x: Vec<u8> = input
        .par_chunks(1 << BLOCK_SIZE_POWER)
        .flat_map(bwt::encode)
        .collect();

    output.append(&mut x);

    output
}

pub fn decode(mut input: &[u8]) -> Vec<u8> {
    let block_size: usize = input.read_var_int().unwrap();
    log::info!("Found block size: {block_size}");
    input
        .par_chunks((1 << block_size) + 4)
        .flat_map(bwt::decode)
        .collect()
}
