use nmea::{LineAssembler, LineError, Sentence, parse_line};

fn sentence(body: &str) -> Vec<u8> {
    let cs = body.bytes().fold(0u8, |a, b| a ^ b);
    format!("${body}*{cs:02X}\r\n").into_bytes()
}

fn run(bytes: &[u8], chunk: usize) -> Vec<Result<Sentence, LineError>> {
    let mut asm = LineAssembler::new();
    let mut out = Vec::new();
    for c in bytes.chunks(chunk) {
        for &b in c {
            if let Some(line) = asm.push_byte(b) {
                out.push(parse_line(line));
            }
        }
    }
    out
}

#[test]
fn gsa_through_full_pipeline() {
    let data = sentence("GPGSA,A,3,04,05,,09,12,,,24,,,,,2.5,1.3,2.1");
    for chunk in 1..=data.len() {
        let mut r = run(&data, chunk);
        assert_eq!(r.len(), 1, "chunk {chunk}");
        let Ok(Sentence::GSA(g)) = r.remove(0) else {
            panic!("not a GSA at chunk {chunk}");
        };
        assert_eq!(g.prns[0], Some(4));
        assert_eq!(g.prns[3], Some(9));
        assert_eq!(g.prns[7], Some(24));
        assert_eq!(g.prns[11], None);
        assert_eq!(g.pdop_x100, 250);
        assert_eq!(g.hdop_x100, 130);
        assert_eq!(g.vdop_x100, 210);
    }
}

#[test]
fn bad_checksum_does_not_poison_next_line() {
    let mut data = b"$GPGSA,A,3,04,,,,,,,,,,,,2.5,1.3,2.1*00\r\n".to_vec();
    data.extend(sentence("GPGSA,A,3,04,,,,,,,,,,,,2.5,1.3,2.1"));
    let r = run(&data, 5);
    assert_eq!(r.len(), 2);
    assert!(r[0].is_err());
    assert!(matches!(r[1], Ok(Sentence::GSA(_))));
}

#[test]
fn unknown_sentence_is_not_an_error() {
    let r = run(&sentence("GPVTG,054.7,T,034.4,M,005.5,N,010.2,K"), 3);
    assert!(matches!(r[0], Ok(Sentence::Unknown)));
}
