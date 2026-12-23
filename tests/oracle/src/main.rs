// Copyright 2026 The safetensors-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes files and what the Rust crate gives for each, to the file named on the command line. A line is
// `R FILE ANSWER` for a file to read, or `W TENSORS METADATA ANSWER` for tensors to write. Bytes are in hex, and `-`
// is empty.
//
// A reading's answer is `err:KIND` or `ok:` then the metadata and the tensors in the order of their offsets. A
// writing's answer is the file's bytes, or `err:KIND`.

use safetensors::tensor::{Dtype, SafeTensorError, TensorView};
use safetensors::{serialize, SafeTensors};
use std::collections::HashMap;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }
}

const DTYPES: [Dtype; 22] = [
    Dtype::BOOL, Dtype::F4, Dtype::F6_E2M3, Dtype::F6_E3M2, Dtype::U8, Dtype::I8, Dtype::F8_E5M2, Dtype::F8_E4M3, Dtype::F8_E8M0, Dtype::F8_E4M3FNUZ, Dtype::F8_E5M2FNUZ, Dtype::I16, Dtype::U16, Dtype::F16, Dtype::BF16, Dtype::I32, Dtype::U32, Dtype::F32, Dtype::C64, Dtype::F64, Dtype::I64, Dtype::U64,
];

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn kind(e: &SafeTensorError) -> String {
    match e {
        SafeTensorError::InvalidHeader(_) => "InvalidHeader".into(),
        SafeTensorError::InvalidHeaderDeserialization(_) => "InvalidHeaderDeserialization".into(),
        SafeTensorError::HeaderTooLarge => "HeaderTooLarge".into(),
        SafeTensorError::HeaderTooSmall => "HeaderTooSmall".into(),
        SafeTensorError::InvalidHeaderLength => "InvalidHeaderLength".into(),
        SafeTensorError::TensorNotFound(n) => format!("TensorNotFound.{}", hex(n.as_bytes())),
        SafeTensorError::TensorInvalidInfo => "TensorInvalidInfo".into(),
        SafeTensorError::InvalidOffset(n) => format!("InvalidOffset.{}", hex(n.as_bytes())),
        SafeTensorError::InvalidTensorView(..) => "InvalidTensorView".into(),
        SafeTensorError::MetadataIncompleteBuffer => "MetadataIncompleteBuffer".into(),
        SafeTensorError::ValidationOverflow => "ValidationOverflow".into(),
        SafeTensorError::MisalignedSlice => "MisalignedSlice".into(),
        _ => "Other".into(),
    }
}

// What reading a file gives, written so that a test can compare it.
fn read(file: &[u8]) -> String {
    match SafeTensors::deserialize(file) {
        Err(e) => format!("err:{}", kind(&e)),
        Ok(st) => {
            let (_, metadata) = SafeTensors::read_metadata(file).unwrap();
            let mut out = String::from("ok:");
            match metadata.metadata() {
                None => out.push('n'),
                Some(map) => {
                    let mut pairs: Vec<_> = map.iter().collect();
                    pairs.sort();
                    out.push('m');
                    for (k, v) in pairs {
                        out.push_str(&format!(".{}.{}", hex(k.as_bytes()), hex(v.as_bytes())));
                    }
                }
            }
            let mut all: Vec<_> = metadata.tensors().into_iter().map(|(n, i)| (i.data_offsets, n)).collect();
            all.sort();
            for ((s, e), name) in all {
                let view = st.tensor(&name).unwrap();
                let shape: Vec<String> = view.shape().iter().map(|d| d.to_string()).collect();
                out.push_str(&format!(
                    "/{}.{:?}.{}.{}.{}.{}",
                    hex(name.as_bytes()),
                    view.dtype(),
                    if shape.is_empty() { "-".to_string() } else { shape.join("_") },
                    s,
                    e,
                    hex(view.data())
                ));
            }
            out.push_str(&format!("/{}", st.len()));
            out
        }
    }
}

// A name with letters, an escape or two, and sometimes a byte outside ASCII.
fn name(random: &mut Random) -> String {
    let parts = ["a", "b", "w", "x.y", "_", "é", "\"", "\\", "\n", "\u{1}", "€", "/", " ", "__metadata_"];
    let mut s = String::new();
    for _ in 0..1 + random.below(3) {
        s.push_str(parts[random.below(parts.len() as u64) as usize]);
    }
    s
}

struct Tensor {
    name: String,
    dtype: Dtype,
    shape: Vec<usize>,
    data: Vec<u8>,
}

fn tensors(random: &mut Random) -> Vec<Tensor> {
    let mut all = Vec::new();
    for _ in 0..random.below(5) {
        let dtype = DTYPES[random.below(22) as usize];
        let shape: Vec<usize> = (0..random.below(4)).map(|_| random.below(4) as usize).collect();
        let count: usize = shape.iter().product();
        let bits = count * dtype.bitsize();
        if bits % 8 != 0 {
            continue;
        }
        let data: Vec<u8> = (0..bits / 8).map(|_| random.below(256) as u8).collect();
        let name = name(random);
        if all.iter().any(|t: &Tensor| t.name == name) {
            continue;
        }
        all.push(Tensor { name, dtype, shape, data });
    }
    all
}

fn metadata(random: &mut Random, most: u64) -> Option<HashMap<String, String>> {
    match random.below(3) {
        0 => None,
        _ => {
            let mut map = HashMap::new();
            for _ in 0..random.below(most + 1) {
                map.insert(name(random), name(random));
            }
            Some(map)
        }
    }
}

fn write(tensors: &[Tensor], metadata: Option<HashMap<String, String>>) -> Result<Vec<u8>, SafeTensorError> {
    let views: Vec<(String, TensorView)> = tensors
        .iter()
        .map(|t| (t.name.clone(), TensorView::new(t.dtype, t.shape.clone(), &t.data).unwrap()))
        .collect();
    serialize(views, metadata)
}

// The header of a file and its data.
fn split(file: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let n = u64::from_le_bytes(file[..8].try_into().unwrap()) as usize;
    (file[8..8 + n].to_vec(), file[8 + n..].to_vec())
}

fn framed(header: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = (header.len() as u64).to_le_bytes().to_vec();
    out.extend_from_slice(header);
    out.extend_from_slice(data);
    out
}

fn replace_once(text: &str, from: &str, to: &str, random: &mut Random) -> String {
    let at: Vec<usize> = text.match_indices(from).map(|(i, _)| i).collect();
    if at.is_empty() {
        return text.to_string();
    }
    let i = at[random.below(at.len() as u64) as usize];
    format!("{}{}{}", &text[..i], to, &text[i + from.len()..])
}

// A valid file broken, or changed and still valid, in one of many ways.
fn broken(file: &[u8], random: &mut Random) -> Vec<u8> {
    let (header, data) = split(file);
    let text = String::from_utf8(header.clone()).unwrap();
    let mut out = file.to_vec();
    match random.below(24) {
        0 => {
            let i = random.below(out.len() as u64) as usize;
            out[i] ^= 1 << random.below(8);
        }
        1 => out.truncate(random.below(out.len() as u64) as usize),
        2 => out.extend((0..1 + random.below(8)).map(|_| random.below(256) as u8)),
        3 => {
            let n = header.len() as i64 + [-9, -8, -1, 1, 7, 8, 100][random.below(7) as usize];
            out[..8].copy_from_slice(&(n.max(0) as u64).to_le_bytes());
        }
        4 => out[..8].copy_from_slice(&[100000001u64, u64::MAX, 1 << 40][random.below(3) as usize].to_le_bytes()),
        5 => {
            let ws = [" ", "\t", "\n", "\r", "\u{0}", "\u{feff}", "\u{b}"][random.below(7) as usize];
            let i = text.char_indices().map(|(i, _)| i).nth(random.below(text.chars().count() as u64) as usize).unwrap();
            let t = format!("{}{}{}", &text[..i], ws, &text[i..]);
            out = framed(t.as_bytes(), &data);
        }
        6 => out = framed(replace_once(&text, "\"dtype\":", "\"dtype\":\"F32\",\"dtype\":", random).as_bytes(), &data),
        7 => out = framed(replace_once(&text, "{\"dtype\"", "{\"extra\":[1,{\"a\":null}],\"dtype\"", random).as_bytes(), &data),
        8 => {
            let d = 118 + random.below(14) as usize;
            let deep = format!("{}{}", "[".repeat(d), "]".repeat(d));
            out = framed(replace_once(&text, "{\"dtype\"", &format!("{{\"deep\":{deep},\"dtype\""), random).as_bytes(), &data);
        }
        9 => {
            let to = ["\"f32\"", "\"F128\"", "\"U8 \"", "1", "null"][random.below(5) as usize];
            let mut t = text.clone();
            for d in DTYPES {
                t = t.replace(&format!("\"dtype\":\"{d:?}\""), &format!("\"dtype\":{to}"));
            }
            out = framed(t.as_bytes(), &data);
        }
        10 => {
            let to = ["-1", "1.0", "1e0", "01", "18446744073709551615", "18446744073709551616", "\"1\""][random.below(7) as usize];
            out = framed(replace_once(&text, "[0", &format!("[{to}"), random).as_bytes(), &data);
        }
        11 => out = framed(replace_once(&text, ",\"shape\":[", ",\"shape\":[2,", random).as_bytes(), &data),
        12 => {
            let field = [",\"shape\":", ",\"data_offsets\":", "\"dtype\":"][random.below(3) as usize];
            out = framed(replace_once(&text, field, ",\"gone\":", random).as_bytes(), &data);
        }
        13 => {
            let to = ["{}", "null", "{\"k\":1}", "{\"k\":null}", "{\"k\":\"v\",\"k\":\"w\"}", "[]"][random.below(6) as usize];
            let t = if text.contains("\"__metadata__\":{") {
                let i = text.find("\"__metadata__\":{").unwrap() + 15;
                let j = i + text[i..].find('}').unwrap() + 1;
                format!("{}{}{}", &text[..i], to, &text[j..])
            } else {
                text.replacen('{', &format!("{{\"__metadata__\":{to},"), 1).replace(",}", "}")
            };
            out = framed(t.as_bytes(), &data);
        }
        14 => {
            // The same name twice.
            if let (Some(i), Some(j)) = (text.find(":{\"dtype\""), text.find('}')) {
                let start = text[..i].rfind(",\"").map(|k| k + 1).unwrap_or(1);
                if start < i && j > i {
                    let entry = text[start..=j].to_string();
                    out = framed(text.replacen('{', &format!("{{{entry},"), 1).as_bytes(), &data);
                }
            }
        }
        15 => {
            let i = random.below(text.len() as u64) as usize;
            if text.is_char_boundary(i) && text.is_char_boundary(i + 1) {
                let t = format!("{}{}", &text[..i], &text[i + 1..]);
                out = framed(t.as_bytes(), &data);
            }
        }
        16 => {
            let i = random.below(text.len() as u64) as usize;
            if text.is_char_boundary(i) {
                let c = ["{", "}", "[", "]", ":", ",", "\"", "0", "\\", "a"][random.below(10) as usize];
                out = framed(format!("{}{}{}", &text[..i], c, &text[i..]).as_bytes(), &data);
            }
        }
        17 => out = framed(header.as_slice(), &data[..data.len().saturating_sub(1)]),
        18 => out = framed(&[header.as_slice(), b"  "].concat(), &data),
        19 => {
            let mut bad = header.clone();
            let i = random.below(bad.len() as u64) as usize;
            bad[i] = [0xff, 0xc3, 0x80, 0xed][random.below(4) as usize];
            out = framed(&bad, &data);
        }
        20 => out = framed(b"[]", &[]),
        21 => {
            // Two tensors' offsets swapped.
            let at: Vec<usize> = text.match_indices("\"data_offsets\":[").map(|(i, _)| i + 16).collect();
            if at.len() >= 2 {
                let a = &text[at[0]..at[0] + text[at[0]..].find(']').unwrap()];
                let b = &text[at[1]..at[1] + text[at[1]..].find(']').unwrap()];
                let t = format!(
                    "{}{}{}{}{}",
                    &text[..at[0]],
                    b,
                    &text[at[0] + a.len()..at[1]],
                    a,
                    &text[at[1] + b.len()..]
                );
                out = framed(t.as_bytes(), &data);
            }
        }
        22 => out = framed(replace_once(&text, "]}", "],\"data_offsets\":[0,0]}", random).as_bytes(), &data),
        _ => {
            let i = random.below(8) as usize;
            out = out[..i.min(out.len())].to_vec();
        }
    }
    out
}

fn main() {
    let file = std::env::args().nth(1).expect("name the file to write");
    if let Some(folder) = std::path::Path::new(&file).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut random = Random(20261223);
    let mut out = String::new();
    for round in 0..3000 {
        let file = write(&tensors(&mut random), metadata(&mut random, 3)).unwrap();
        // Writing: at most one metadata key, since the crate writes several in no fixed order.
        let ts = tensors(&mut random);
        let meta = metadata(&mut random, 1);
        let shown: Vec<String> = ts
            .iter()
            .map(|t| {
                let shape: Vec<String> = t.shape.iter().map(|d| d.to_string()).collect();
                format!(
                    "{}.{:?}.{}.{}",
                    hex(t.name.as_bytes()),
                    t.dtype,
                    if shape.is_empty() { "-".to_string() } else { shape.join("_") },
                    hex(&t.data)
                )
            })
            .collect();
        let shown_meta = match &meta {
            None => "n".to_string(),
            Some(m) => {
                let mut s = "m".to_string();
                for (k, v) in m {
                    s.push_str(&format!(".{}.{}", hex(k.as_bytes()), hex(v.as_bytes())));
                }
                s
            }
        };
        let written = write(&ts, meta);
        // A case is kept when its file reads back.
        if let Ok(bytes) = &written {
            if SafeTensors::deserialize(bytes).is_err() {
                continue;
            }
        }
        let answer = match &written {
            Ok(bytes) => hex(bytes),
            Err(e) => format!("err:{}", kind(e)),
        };
        out.push_str(&format!(
            "W {} {} {}\n",
            if shown.is_empty() { "-".to_string() } else { shown.join("/") },
            shown_meta,
            answer
        ));
        // Reading: a valid file with up to three metadata keys, then the same file broken.
        for k in 0..12 {
            let case = if k == 0 && round % 2 == 0 { file.clone() } else { broken(&file, &mut random) };
            let answer = read(&case);
            // A case is kept if five readings agree.
            if k == 0 && answer.starts_with("err") || (0..4).any(|_| read(&case) != answer) {
                continue;
            }
            out.push_str(&format!("R {} {}\n", hex(&case), answer));
        }
    }
    std::fs::write(&file, out).unwrap();
}
