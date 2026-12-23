// Copyright 2026 The safetensors-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the cases in the files named on the command line, which tests/oracle wrote, and compares what this
// library gives with what the Rust crate gave. Each file that this library writes is also read back.

use safetensors::{dtype_of, serialize, SafeTensorError, SafeTensors, TensorView};

fn push_hex(out: &mut Vec<u8>, bytes: &[u8]) {
    if bytes.is_empty() {
        out.push(b'-');
        return;
    }
    let digits = b"0123456789abcdef";
    for &b in bytes {
        out.push(digits[(b >> 4) as usize]);
        out.push(digits[(b & 15) as usize]);
    }
}

fn push_num(out: &mut Vec<u8>, n: usize) {
    let mut digits: Vec<u8> = Vec::new();
    let mut m = n;
    loop {
        digits.push(b'0' + (m % 10) as u8);
        m /= 10;
        if m == 0 {
            break;
        }
    }
    while let Some(d) = digits.pop() {
        out.push(d);
    }
}

fn unhex(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    if text == b"-" {
        return out;
    }
    let mut i = 0;
    while i + 1 < text.len() {
        let hi = if text[i] <= b'9' { text[i] - b'0' } else { text[i] - b'a' + 10 };
        let lo = if text[i + 1] <= b'9' { text[i + 1] - b'0' } else { text[i + 1] - b'a' + 10 };
        out.push(hi * 16 + lo);
        i += 2;
    }
    out
}

fn split(text: &[u8], at: u8) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= text.len() {
        if i == text.len() || text[i] == at {
            all.push(&text[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn number(text: &[u8]) -> usize {
    let mut n: usize = 0;
    for &c in text {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn push_kind(out: &mut Vec<u8>, e: &SafeTensorError) {
    out.extend_from_slice(b"err:");
    match e {
        SafeTensorError::InvalidHeader => out.extend_from_slice(b"InvalidHeader"),
        SafeTensorError::InvalidHeaderDeserialization => out.extend_from_slice(b"InvalidHeaderDeserialization"),
        SafeTensorError::HeaderTooLarge => out.extend_from_slice(b"HeaderTooLarge"),
        SafeTensorError::HeaderTooSmall => out.extend_from_slice(b"HeaderTooSmall"),
        SafeTensorError::InvalidHeaderLength => out.extend_from_slice(b"InvalidHeaderLength"),
        SafeTensorError::TensorNotFound(n) => {
            out.extend_from_slice(b"TensorNotFound.");
            push_hex(out, n.as_bytes());
        }
        SafeTensorError::TensorInvalidInfo => out.extend_from_slice(b"TensorInvalidInfo"),
        SafeTensorError::InvalidOffset(n) => {
            out.extend_from_slice(b"InvalidOffset.");
            push_hex(out, n.as_bytes());
        }
        SafeTensorError::ValidationOverflow => out.extend_from_slice(b"ValidationOverflow"),
        SafeTensorError::InvalidTensorView => out.extend_from_slice(b"InvalidTensorView"),
        SafeTensorError::MetadataIncompleteBuffer => out.extend_from_slice(b"MetadataIncompleteBuffer"),
        SafeTensorError::MisalignedSlice => out.extend_from_slice(b"MisalignedSlice"),
    }
}

fn push_shape(out: &mut Vec<u8>, shape: &[usize]) {
    if shape.is_empty() {
        out.push(b'-');
    }
    let mut first = true;
    for &d in shape {
        if !first {
            out.push(b'_');
        }
        push_num(out, d);
        first = false;
    }
}

// What reading a file gives, written as the oracle writes it.
fn read(file: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    match SafeTensors::deserialize(file) {
        Err(e) => push_kind(&mut out, &e),
        Ok(st) => {
            out.extend_from_slice(b"ok:");
            match st.metadata().metadata() {
                None => out.push(b'n'),
                Some(pairs) => {
                    out.push(b'm');
                    for pair in pairs {
                        out.push(b'.');
                        push_hex(&mut out, pair.0.as_bytes());
                        out.push(b'.');
                        push_hex(&mut out, pair.1.as_bytes());
                    }
                }
            }
            for entry in st.metadata().tensors() {
                let view = match st.tensor(&entry.0) {
                    Ok(v) => v,
                    Err(_) => return b"lost".to_vec(),
                };
                out.push(b'/');
                push_hex(&mut out, entry.0.as_bytes());
                out.push(b'.');
                out.extend_from_slice(view.dtype().name());
                out.push(b'.');
                push_shape(&mut out, view.shape());
                out.push(b'.');
                push_num(&mut out, entry.1.data_offsets.0);
                out.push(b'.');
                push_num(&mut out, entry.1.data_offsets.1);
                out.push(b'.');
                push_hex(&mut out, view.data());
            }
            out.push(b'/');
            push_num(&mut out, st.len());
        }
    }
    out
}

struct Tensor {
    name: String,
    dtype: Vec<u8>,
    shape: Vec<usize>,
    data: Vec<u8>,
}

fn tensors(text: &[u8]) -> Vec<Tensor> {
    let mut all: Vec<Tensor> = Vec::new();
    if text == b"-" {
        return all;
    }
    for part in split(text, b'/') {
        let fields = split(part, b'.');
        let mut shape: Vec<usize> = Vec::new();
        if fields[2] != b"-" {
            for d in split(fields[2], b'_') {
                shape.push(number(d));
            }
        }
        all.push(Tensor {
            name: String::from_utf8(unhex(fields[0])).unwrap(),
            dtype: fields[1].to_vec(),
            shape,
            data: unhex(fields[3]),
        });
    }
    all
}

fn metadata(text: &[u8]) -> Option<Vec<(String, String)>> {
    if text == b"n" {
        return None;
    }
    let fields = split(text, b'.');
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut i = 1;
    while i + 1 < fields.len() {
        pairs.push((String::from_utf8(unhex(fields[i])).unwrap(), String::from_utf8(unhex(fields[i + 1])).unwrap()));
        i += 2;
    }
    Some(pairs)
}

// Writes the tensors, and gives the answer and whether reading the file back gives them again.
fn write(tensors: &[Tensor], meta: Option<Vec<(String, String)>>) -> (Vec<u8>, bool) {
    let mut views: Vec<(String, TensorView)> = Vec::new();
    for t in tensors {
        let dtype = dtype_of(&t.dtype).unwrap();
        match TensorView::new(dtype, t.shape.clone(), &t.data) {
            Ok(view) => views.push((t.name.clone(), view)),
            Err(_) => return (b"view".to_vec(), false),
        }
    }
    let mut out: Vec<u8> = Vec::new();
    match serialize(views, meta.clone()) {
        Err(e) => {
            push_kind(&mut out, &e);
            (out, true)
        }
        Ok(file) => {
            push_hex(&mut out, &file);
            let back = match SafeTensors::deserialize(&file) {
                Ok(st) => {
                    let mut same = st.len() == tensors.len() && st.metadata().metadata() == &meta;
                    for t in tensors {
                        match st.tensor(&t.name) {
                            Ok(v) => {
                                same = same && v.dtype().name() == &t.dtype[..] && v.shape() == &t.shape[..]
                                    && v.data() == &t.data[..];
                            }
                            Err(_) => same = false,
                        }
                    }
                    same
                }
                Err(_) => false,
            };
            (out, back)
        }
    }
}

fn replay(data: &[u8]) -> (usize, usize, usize) {
    let (mut passed, mut failed, mut round_trips) = (0, 0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let w = split(line, b' ');
            let (got, want, back) = if w[0] == b"R" {
                (read(&unhex(w[1])), w[2].to_vec(), true)
            } else {
                let (got, back) = write(&tensors(w[1]), metadata(w[2]));
                (got, w[3].to_vec(), back)
            };
            if back && w[0] == b"W" {
                round_trips += 1;
            }
            if got == want && back {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    let mut at = 0;
                    while at < got.len() && at < want.len() && got[at] == want[at] {
                        at += 1;
                    }
                    let from = if at > 40 { at - 40 } else { 0 };
                    println!("differs: {}", std::str::from_utf8(&line[..line.len().min(200)]).unwrap_or("?"));
                    println!("   want: ...{}", std::str::from_utf8(&want[from..want.len().min(at + 80)]).unwrap_or("?"));
                    println!("    got: ...{} (read back: {})", std::str::from_utf8(&got[from..got.len().min(at + 80)]).unwrap_or("?"), back);
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed, round_trips)
}

fn main() {
    let (mut passed, mut failed, mut round_trips) = (0, 0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f, r) = replay(&data);
        passed += p;
        failed += f;
        round_trips += r;
    }
    println!("{passed} passed, {failed} failed, {round_trips} files written and read back");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
