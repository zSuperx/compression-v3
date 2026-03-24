use std::collections::VecDeque;

pub fn encode(input: &[u8]) -> Vec<u8> {
    if input.len() == 0 {
        return input.to_vec();
    }

    // Start with empty alphabet and append to it as we find more
    let mut alphabet: Vec<u8> = vec![];
    let mut data: Vec<u8> = vec![];

    // TODO: See if this can be optimized???
    input
        .iter()
        .for_each(|&byte| match alphabet.iter().position(|b| *b == byte) {
            Some(index) => {
                alphabet.remove(index);
                alphabet.insert(0, byte);
                // Since we're dealing with bytes, we know the index in the alphabet
                // is limited by 255 and can be held in a u8
                data.push(index as u8);
            }
            None => {
                alphabet.insert(0, byte);
                data.push((alphabet.len() - 1) as u8);
            }
        });

    let mut print_str: String = alphabet
        .iter()
        .copied()
        .map(|b| match b {
            32..=126 => b as char, // Legible ascii
            _ => '.',              // Unprintable character
        })
        .collect();
    log::info!("Alphabet ({} bytes): {print_str}", alphabet.len());

    // Indicate the end of the alphabet by appending the first byte again
    alphabet.push(alphabet[0]);

    // Append the header & data together
    alphabet.append(&mut data);
    alphabet
}

pub fn decode(mut input: &[u8]) -> Vec<u8> {
    let mut alphabet = VecDeque::new();
    let mut output: Vec<u8> = vec![];
    let mut indices: &[u8] = &[];

    // Split the input at the second occurance of the first byte
    for (index, &byte) in input.iter().enumerate() {
        if alphabet.len() > 1 && alphabet[0] == byte {
            indices = &input[index + 1..];
            break;
        }
        alphabet.push_back(byte);
    }

    let mut print_str: String = alphabet
        .iter()
        .copied()
        .map(|b| match b {
            32..=126 => b as char, // Legible ascii
            _ => '.',              // Unprintable character
        })
        .collect();
    log::info!("Alphabet ({} bytes): {print_str}", alphabet.len());

    let indices: Vec<u8> = indices.into();

    for &index in indices.iter().rev() {
        let head = alphabet.pop_front().unwrap();
        alphabet.insert(index as usize, head);
        output.push(head);
    }
    output.into_iter().rev().collect()
}
