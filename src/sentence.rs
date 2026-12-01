use crate::{
    build_rmc_struct,
    error::LineError,
    gga::{GGA, build_gga_struct},
    gsa::{GSA, build_gsa_struct},
    rmc::RMC,
    verify_checksum,
};

#[derive(Debug)]
pub enum Sentence {
    RMC(RMC),
    GGA(GGA),
    GSA(GSA),
    Unknown,
}

pub fn parse_line(line: &[u8]) -> Result<Sentence, LineError> {
    let body = verify_checksum(line).map_err(|_| LineError::InvalidValue)?;

    let mut parts = body.splitn(2, |&b| b == b',');
    let prefix = parts.next().unwrap_or(&[]);
    let fields = parts.next().unwrap_or(&[]);

    if prefix.len() != 5 {
        return Err(LineError::InvalidValue);
    }

    match &prefix[2..] {
        b"RMC" => Ok(Sentence::RMC(build_rmc_struct(fields)?)),
        b"GGA" => Ok(Sentence::GGA(build_gga_struct(fields)?)),
        b"GSA" => Ok(Sentence::GSA(build_gsa_struct(fields)?)),
        _ => Ok(Sentence::Unknown),
    }
}
