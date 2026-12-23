// Copyright 2026 The safetensors-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times writing and reading a file of 2,000 tensors and about a megabyte of data. bench/rust does the same with the
// Rust crate.

use safetensors::{serialize, Dtype, SafeTensors, TensorView};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 31;
const TENSORS: usize = 2000;

fn report(name: &str, best: u64, answer: usize) {
    println!("{:<12} {:>8}.{:02} us   ({})", name, best / 1000, best % 1000 / 10, answer);
}

fn main() {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..TENSORS * 512 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    let mut names: Vec<String> = Vec::new();
    for i in 0..TENSORS {
        names.push(format!("model.layers.{}.weight", i));
    }
    let mut file: Vec<u8> = Vec::new();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut views: Vec<(String, TensorView)> = Vec::new();
        for i in 0..TENSORS {
            match TensorView::new(Dtype::F32, vec![16, 8], &data[i * 512..i * 512 + 512]) {
                Ok(view) => views.push((names[i].clone(), view)),
                Err(_) => return,
            }
        }
        match serialize(views, None) {
            Ok(bytes) => file = bytes,
            Err(_) => return,
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("serialize", best, file.len());
    let mut best = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        match SafeTensors::deserialize(black_box(&file)) {
            Ok(st) => answer = st.len(),
            Err(_) => return,
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read only", best, answer);
    let mut best = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        match SafeTensors::deserialize(black_box(&file)) {
            Ok(st) => {
                let mut sum = 0;
                for name in st.names() {
                    if let Ok(view) = st.tensor(name) {
                        sum += view.data()[0] as usize;
                    }
                }
                answer = sum;
            }
            Err(_) => return,
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read, lookups", best, answer);
}
