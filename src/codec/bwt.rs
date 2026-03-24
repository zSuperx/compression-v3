use std::io::{Read, Write};

use rdst::{RadixKey, RadixSort};
use suffix_array::SuffixArray;
use var_io::{VarRead, VarWrite};

use crate::utils::perf;

pub fn encode(input: &[u8]) -> Vec<u8> {
    assert!(
        input.len() < (1 << 24),
        "Maximum file size for sequential BWT is 16 MB. For larger files, use PBWT"
    );
    let mut delim_pos_opt = None;
    let mut sa = SuffixArray::new(input)
        .into_parts()
        .1
        .into_iter()
        .enumerate()
        .filter_map(|(idx, pos)| {
            if pos != 0 {
                Some(input[pos as usize - 1])
            } else {
                delim_pos_opt = Some(idx as u32);
                None
            }
        })
        .collect();

    let delim_pos = delim_pos_opt.expect("Could not find BWT delimiter");
    log::info!("Writing delimiter position: {delim_pos}");
    let mut header = vec![];
    header.write_all(&delim_pos.to_le_bytes()).unwrap();
    header.append(&mut sa);
    header
}

pub fn decode(mut input: &[u8]) -> Vec<u8> {
    assert!(
        input.len() < (1 << 24),
        "Maximum file size for sequential BWT is 16 MB. For larger files, use PBWT"
    );
    let mut time = std::time::Instant::now();
    let mut buf = [0u8; 4];
    input.read_exact(&mut buf).unwrap();
    let delim_pos = u32::from_le_bytes(buf);
    log::info!("Found delimiter position: {delim_pos}");
    let mut histogram = [0u32; 256];
    for &byte in input.iter() {
        histogram[byte as usize] += 1;
    }
    perf(&mut time, "Made histogram");

    let mut start_offsets = [0u32; 257];
    for i in 1..start_offsets.len() {
        start_offsets[i] = start_offsets[i - 1] + histogram[i - 1];
        start_offsets[i - 1] += 1;
    }
    perf(&mut time, "Calculated start offsets");

    let mut jump_table = vec![0u32; input.len()];
    for (i, &byte) in input.iter().enumerate() {
        jump_table[i] = start_offsets[byte as usize] << 8 | byte as u32;
        start_offsets[byte as usize] += 1;
    }
    perf(&mut time, "Built jump table");

    let mut output = Vec::with_capacity(input.len());
    let mut index = 0u32;
    let mut byte = 0;
    while index != delim_pos {
        index -= (index > delim_pos) as u32;
        byte = (jump_table[index as usize] & u8::MAX as u32) as u8;
        index = jump_table[index as usize] >> 8;
        output.push(byte);
    }
    perf(&mut time, "Finished");
    output.reverse();
    output
}
