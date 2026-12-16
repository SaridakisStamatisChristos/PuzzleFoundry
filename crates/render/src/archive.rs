//! ZIP32 stored archives; deterministic, no compression, no paths outside archive root.
use std::collections::BTreeSet;
fn u16le(b:&mut Vec<u8>,n:u16){b.extend(n.to_le_bytes());}
fn u32le(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes());}
fn crc32(data:&[u8])->u32{
    let mut crc=!0u32;
    for &v in data{crc^=v as u32;for _ in 0..8{crc=(crc>>1)^(0xedb88320&0u32.wrapping_sub(crc&1));}}
    !crc
}
pub fn zip(entries:&[(String,Vec<u8>)])->Result<Vec<u8>,String>{
    if entries.is_empty()||entries.len()>u16::MAX as usize{return Err("invalid archive size".into());}
    let mut names=BTreeSet::new();let mut out=vec![];let mut cd=vec![];
    for(name,data)in entries{
        if name.is_empty()||name.len()>255||!name.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'.'|b'-'|b'_'))||matches!(name.as_str(),"."|"..")||!names.insert(name){return Err("unsafe or duplicate filename".into());}
        let n=name.len()as u16;
        let size=u32::try_from(data.len()).map_err(|_|"ZIP32 entry too large")?;
        let offset=u32::try_from(out.len()).map_err(|_|"ZIP32 offset too large")?;
        let crc=crc32(data);
        u32le(&mut out,0x04034b50);u16le(&mut out,20);u16le(&mut out,0);u16le(&mut out,0);u16le(&mut out,0);u16le(&mut out,33);
        u32le(&mut out,crc);u32le(&mut out,size);u32le(&mut out,size);u16le(&mut out,n);u16le(&mut out,0);out.extend(name.as_bytes());out.extend(data);
        u32le(&mut cd,0x02014b50);u16le(&mut cd,20);u16le(&mut cd,20);u16le(&mut cd,0);u16le(&mut cd,0);u16le(&mut cd,0);u16le(&mut cd,33);
        u32le(&mut cd,crc);u32le(&mut cd,size);u32le(&mut cd,size);u16le(&mut cd,n);u16le(&mut cd,0);u16le(&mut cd,0);u16le(&mut cd,0);u16le(&mut cd,0);u32le(&mut cd,0);u32le(&mut cd,offset);cd.extend(name.as_bytes());
        if out.len()>512*1024*1024{return Err("archive exceeds 512 MiB limit".into());}
    }
    let start=out.len()as u32;let size=cd.len()as u32;out.extend(cd);
    u32le(&mut out,0x06054b50);u16le(&mut out,0);u16le(&mut out,0);u16le(&mut out,entries.len()as u16);u16le(&mut out,entries.len()as u16);u32le(&mut out,size);u32le(&mut out,start);u16le(&mut out,0);
    Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn archive(){assert_eq!(crc32(b"123456789"),0xcbf43926);assert!(zip(&[("../bad".into(),vec![])]).is_err());let b=zip(&[("a.txt".into(),b"hello".to_vec())]).unwrap();assert_eq!(&b[..4],b"PK\x03\x04");assert_eq!(&b[b.len()-22..b.len()-18],b"PK\x05\x06");}
}
