#![allow(unused)]
mod args;
mod codec;
mod utils;

use std::{
    io::{Read, Write},
    sync::RwLock,
};

use anyhow::anyhow;
use codec::*;
use var_io::{VarRead, VarWrite};

use crate::{args::Opts, utils::perf};

fn main() {
    // does this make me chaotic evil or just stupid lol
    // either way, i don't care
    if let Err(s) = main2() {
        eprintln!("{s}");
        std::process::exit(1);
    }
}

fn main2() -> anyhow::Result<()> {
    let opts = args::parse(&mut std::env::args().peekable());

    env_logger::Builder::from_default_env()
        .format(|buf, record| {
            let prefix = CURRENT_CODEC
                .read()
                .unwrap()
                .map(|c| format!("[{c:?}]"))
                .unwrap_or("".into());
            writeln!(buf, "{prefix}\t{}", record.args())
        })
        .filter_level(if opts.verbose {
            log::LevelFilter::Info
        } else {
            log::LevelFilter::Warn
        })
        .init();

    match &opts.compress {
        true => compress(opts),
        false => decompress(opts),
    }?;

    Ok(())
}

// cursed
static CURRENT_CODEC: RwLock<Option<Codec>> = RwLock::new(None);

fn compress(opts: Opts) -> anyhow::Result<()> {
    let input_contents = std::fs::read(opts.input_file)?;
    let mut to_write = vec![0x69u8, 0x67u8]; // Magic numbers
    let mut header = vec![];
    let mut output_contents = input_contents;
    let mut time = std::time::Instant::now();
    for codec in opts.codec_order {
        *CURRENT_CODEC.write().unwrap() = Some(codec);
        header.write_var_int(codec as usize)?;
        log::info!("Encoding started");
        output_contents = codec.functions().0(output_contents.as_slice());
        perf(&mut time, format!("Encoding finished").as_str());
    }
    header.push(0x0); // Null-terminated to signify where the header ends and data begins
    to_write.append(&mut header);
    to_write.append(&mut output_contents);

    std::fs::write(opts.output_file, to_write)?;
    Ok(())
}

fn decompress(opts: Opts) -> anyhow::Result<()> {
    let _input_contents = std::fs::read(opts.input_file)?;
    let mut input_contents = _input_contents.as_slice();
    // Read magic number
    let mut magic_numbers = [0; 2];
    input_contents.read_exact(&mut magic_numbers)?;
    if magic_numbers != [0x69, 0x67] {
        eprintln!("This doesn't look like a pkz file. Aborting...");
        std::process::exit(2);
    }
    let mut codec_order = vec![];
    loop {
        // Read 1 byte at a time to decode the header
        let v = input_contents.read_var_int::<usize>()?;
        if v == 0 {
            break;
        } else {
            codec_order.push(Codec::from_repr(v).ok_or(anyhow!("Unknown codec variant: {v}"))?)
        }
    }
    codec_order.reverse();

    let mut output_contents = input_contents;
    let mut tmp = vec![];
    let mut time = std::time::Instant::now();
    for codec in codec_order {
        *CURRENT_CODEC.write().unwrap() = Some(codec);
        log::info!("Decoding started");
        tmp = codec.functions().1(output_contents);
        output_contents = tmp.as_slice();
        perf(&mut time, format!("Decoding finished").as_str());
    }

    std::fs::write(opts.output_file, output_contents)?;
    Ok(())
}
