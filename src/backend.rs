use std::fs;
use std::io;

pub fn compress(filepath: String) -> io::Result<()> {
    println!("Compressing File...");
    let content = fs::read(&filepath)?;
    let mut output = Vec::new();

    let mut i = 0;
    while i < content.len() {
        let byte = content[i];
        let mut count = 1usize;
        while i + count < content.len() && content[i + count] == byte {
            count += 1;
        }

        let count_bytes = count.to_le_bytes();
        let len = count_bytes.iter().take_while(|&&b| b != 0).count().max(1);
        output.push(len as u8);
        output.extend_from_slice(&count_bytes[..len]);
        output.push(byte);

        i += count;
    }

    fs::write(&filepath, output)?;
    println!("Done!");
    Ok(())
}

pub fn decompress(filepath: String) -> io::Result<()> {
    println!("Decompressing File...");
    let content = fs::read(&filepath)?;
    let mut output = Vec::new();

    let mut i = 0;
    while i < content.len() {
        let len = content[i] as usize;
        i += 1;

        let mut count = 0usize;
        for j in 0..len {
            count |= (content[i + j] as usize) << (8 * j);
        }
        i += len;

        if i < content.len() {
            let byte = content[i];
            output.extend(std::iter::repeat(byte).take(count));
            i += 1;
        }
    }

    fs::write(&filepath, output)?;
    println!("Done!");
    Ok(())
}
