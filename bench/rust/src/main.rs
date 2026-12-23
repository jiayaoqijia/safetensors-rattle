// Copyright 2026 The safetensors-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark, with the Rust crate: the same work as bench/src/main.rs.

use safetensors::tensor::{Dtype, TensorView};
use safetensors::{serialize, SafeTensors};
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
    let names: Vec<String> = (0..TENSORS).map(|i| format!("model.layers.{}.weight", i)).collect();
    let mut file: Vec<u8> = Vec::new();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        let views: Vec<(String, TensorView)> = (0..TENSORS)
            .map(|i| (names[i].clone(), TensorView::new(Dtype::F32, vec![16, 8], &data[i * 512..i * 512 + 512]).unwrap()))
            .collect();
        file = serialize(views, None).unwrap();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("serialize", best, file.len());
    let mut best = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let st = SafeTensors::deserialize(black_box(&file)).unwrap();
        answer = st.len();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read only", best, answer);
    let mut best = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let st = SafeTensors::deserialize(black_box(&file)).unwrap();
        let mut sum = 0;
        for name in st.names() {
            sum += st.tensor(name).unwrap().data()[0] as usize;
        }
        answer = sum;
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read, lookups", best, answer);
}
