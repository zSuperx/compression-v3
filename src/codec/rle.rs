// Idea: instead of escaping delimiters, just do the raw RLE replacement:
// aaaabbbccccc -> 4, 0, 5, 7, 0, a, b, b, b, c
//                 \_______/   ^
//                  header     |
//                             |
//          repeat of 0 marks end of header
//
// but 3 important things:
// 1. nv is a VarInt of n, so it still takes 1 byte if small enough
// 2. header is a list of (repeat, offset) pairs, null terminated
// 3. replacement is only done if repeat > 4, since thats when it becomes worth it

use var_io::{VarRead, VarWrite};

use crate::utils::perf;

const MIN_REPEAT_COUNT: usize = 4;

pub fn encode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return vec![0x0];
    }

    let mut header = vec![];
    let mut output = vec![];

    let mut count: usize = 1;
    let mut repeat_byte = input[0];
    for &current_byte in input[1..].into_iter() {
        if current_byte != repeat_byte {
            // If we see a repeated sequence of only 3 bytes,
            // it's more efficient to just write those 3 bytes
            if count <= MIN_REPEAT_COUNT {
                (0..count).for_each(|_| output.push(repeat_byte));
            } else {
                // append (repeat, offset) to header
                output.push(repeat_byte);
                header.write_var_int(count).unwrap();
                header.write_var_int(output.len() - 1).unwrap();
            }
            // Reset the count and repeat_byte
            count = 1;
            repeat_byte = current_byte;
        } else {
            count += 1;
        }
    }

    // Deal with the last byte
    if count < MIN_REPEAT_COUNT {
        (0..count).for_each(|_| output.push(repeat_byte));
    } else {
        // append (repeat, offset) to header
        output.push(repeat_byte);
        header.write_var_int(count).unwrap();
        header.write_var_int(output.len() - 1).unwrap();
    }

    header.push(0x0); // Null terminate the header
    header.append(&mut output);
    header
}

pub fn decode(mut input: &[u8]) -> Vec<u8> {
    let mut buf = [0u8];
    // Read the header. This tells us which bytes were repeated how many times
    let mut header = vec![];
    loop {
        let count: usize = input
            .read_var_int()
            .expect("Malformed VarInt in RLE header");
        if count == 0 {
            // We hit the Null-terminator, aka end of header section
            break;
        }
        let offset: usize = input
            .read_var_int()
            .expect("Malformed VarInt in RLE header");
        header.push((count, offset));
    }

    let mut output = vec![];
    let mut added_bytes = 0;
    let mut repeats = header.iter();
    let mut current_repeat = repeats.next();

    for (index, &byte) in input.iter().enumerate() {
        if let Some((count, offset)) = current_repeat
            && index == *offset
        {
            (0..*count).for_each(|_| output.push(input[*offset]));
            current_repeat = repeats.next();
        } else {
            output.push(byte);
        }
    }

    output
}

#[cfg(test)]
mod test {
    use crate::utils::print_bytes;

    use super::*;

    #[test]
    fn test_rle_encode() {
        let original: Vec<u8> = b"aaaaabbbbbaaa".into();
        print!("ORIGINAL:\t");
        print_bytes(&original);

        let output = encode(&original);
        print!("ENCODED:\t");
        print_bytes(&output);

        let input = decode(&output);
        print!("DECODED:\t");
        print_bytes(&input);

        assert_eq!(input, original);
    }
}
