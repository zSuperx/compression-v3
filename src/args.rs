use std::iter::Peekable;

use crate::codec::Codec;

#[derive(Debug)]
pub struct Opts {
    pub compress: bool,
    pub input_file: String,
    pub output_file: String,
    pub codec_order: Vec<Codec>,
    pub verbose: bool,
}

pub fn parse<T: Iterator<Item = String>>(args: &mut Peekable<T>) -> Opts {
    args.next(); // skip argv[0]
    let mut compress_opt: Option<bool> = None;
    let mut input_file_opt: Option<String> = None;
    let mut output_file_opt: Option<String> = None;
    let mut codec_order_opt: Option<Vec<_>> = None;
    let mut verbose = false;

    while let Some(arg) = &args.next() {
        match arg.as_str() {
            "-v" | "--verbose" => verbose = true,
            flag @ ("-c" | "--compress" | "-d" | "--decompress") => match compress_opt {
                None => {
                    compress_opt = Some(!flag.contains('d'));
                    if args.peek().is_some_and(|s| !s.starts_with('-')) {
                        output_file_opt = args.next();
                    }
                }
                _ => usage_and_die("Only one of -d or -c can be used."),
            },
            "-s" | "--schema" => {
                let schema = args
                    .next()
                    .unwrap_or_else(|| usage_and_die("Missing schema"));

                codec_order_opt = Some(
                    schema
                        .trim_matches(',')
                        .split(',')
                        .map(|s| {
                            s.try_into().unwrap_or_else(|_| {
                                usage_and_die(&format!("Unknown codec \"{s}\""))
                            })
                        })
                        .collect(),
                );
            }

            x => {
                if x.starts_with('-') {
                    usage_and_die(&format!("Unknown option \"{x}\""));
                }
                match input_file_opt {
                    None => input_file_opt = Some(x.into()),
                    _ => usage_and_die(&format!(
                        "Only 1 input file can be specified at a time: \"{x}\""
                    )),
                }
            }
        }
    }
    let compress = compress_opt.unwrap_or(true);
    let input_file = input_file_opt.unwrap_or_else(|| usage_and_die("Missing input file path"));
    let output_file = output_file_opt.unwrap_or_else(|| {
        let mut out = input_file.clone();
        if compress {
            if input_file.ends_with(".pkz") {
                usage_and_die("When compressing a file that already has a .pkz suffix, please specify the output path with -c");
            }
            out.push_str(".pkz");
        } else {
            out = out.strip_suffix(".pkz").unwrap_or_else(|| usage_and_die("When decompressing a file that doesn't end in .pkz, please specify the output path with -d")).into();
        }
        out
    });
    let codec_order = codec_order_opt.unwrap_or({
        use crate::Codec::*;
        vec![PBwt, Mtf, Rle, Huff]
    });

    Opts {
        compress,
        input_file,
        output_file,
        codec_order,
        verbose,
    }
}

fn usage_and_die(msg: &str) -> ! {
    eprintln!(
        r#"{msg}

Usage: {} <INPUT_FILE> [OPTIONS]

OPTIONS:
    -c, --compress OUTPUT_FILE          Compress the input file. Defaults to "<INPUT_FILE>.pkz".
                                        -c is assumed unless -d is supplied.

    -d, --decompress OUTPUT_FILE        Decompress the input file. Defaults to stripping the
                                        ".pkz" suffix from <INPUT_FILE>

    -s, --schema SCHEMA                 A comma-separated list of codecs to compress the input file 
                                        with. This option is ignored in decompress mode. Valid
                                        codecs are...

                                            rle  - Run-length encoding
                                            bwt  - Burrows-Wheeler transform (file size must be < 16 MB)
                                            pbwt - Partitioned (and parallel) Burrows-Wheeler transform
                                            mtf  - Move to front encoding
                                            huff - Huffman coding

                                        Defaults to [pbwt,mtf,rle,huff]"#,
        std::env::args().next().unwrap()
    );
    std::process::exit(1);
}
