use nmea::{LineAssembler, parse_line, verify_checksum};

fn main() {
    let raw: &[u8] = include_bytes!("../tests/data/sample.nmea");

    // cargo run --example replay -- 7   (feed in 7-byte chunks)
    let chunk_size: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(raw.len());

    let mut asm = LineAssembler::new();
    let (mut ok, mut err) = (0, 0);

    for chunk in raw.chunks(chunk_size) {
        for &b in chunk {
            if let Some(line) = asm.push_byte(b) {
                if let Ok(body) = verify_checksum(line) {
                    println!("BODY  {}", String::from_utf8_lossy(body));
                }
                match parse_line(line) {
                    Ok(s) => {
                        ok += 1;
                        println!("OK    {s:?}");
                    }
                    Err(e) => {
                        err += 1;
                        println!("ERR   {e:?}  <- {}", String::from_utf8_lossy(line));
                    }
                }
            }
        }
    }
    println!("--- {ok} parsed, {err} errors");
}
