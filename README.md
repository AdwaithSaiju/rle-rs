# RLE-RS

A simple RLE (Run-Length Encoding) compressor/decompressor written in Rust.

## Usage

```bash
cargo build --release
./target/release/rle compress <file>
./target/release/rle decompress <file>
```

## How it Works

RLE compresses consecutive identical bytes into a compact format:

```
Original:  aaaaaabbbbbccd
Compressed: [len][count][a][len][count][b][len][count][c][len][count][d]
```

Each run is stored as:
- 1 byte: length of the count
- N bytes: the count value
- 1 byte: the repeated byte

This approach handles any byte value correctly, including digits in text.

## Examples

```bash
echo -n "aaaaaaaaaa" > test.txt
./target/release/rle compress test.txt
cat test.txt   # shows compressed binary data

./target/release/rle decompress test.txt
cat test.txt   # original text restored
```

## Compression Ratio

| Run Length | Compression |
|------------|-------------|
| 10 bytes   | 70% smaller |
| 100 bytes  | ~96% smaller |
| 1000 zeros | 99.7% smaller |

RLE only compresses well with long runs of identical bytes. Random or short-run data may expand.

## Supported Files

**Works well:**
- `.bmp` - uncompressed images
- `.raw` - camera sensor data
- `.sav` - game save files with padding
- `.bin` - ROM dumps, disk images
- Files with lots of zeros or repeated bytes

**Does not work:**
- `.txt` - text files
- `.jpg`, `.png`, `.mp4`, `.mp3` - already compressed
- `.zip`, `.rar`, `.7z` - archives
- `.exe`, `.dll` - executables

RLE is best for files with long runs of identical bytes like sparse files, blank areas in images, or uninitialized data.
