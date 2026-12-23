---
name: safetensors-rattle
description: "Use safetensors-rattle, the safetensors file format of the Rust crate safetensors 0.8.0 with proofs for Rattle. Use when Rattle code (.rt files) reads or writes safetensors files with `SafeTensors::deserialize`, `read_metadata`, `tensors`, `tensor`, `names`, `len`, `is_empty`, `Metadata`, `TensorView`, `Dtype` or `serialize`, when porting Rust code that uses the `safetensors` crate, or when a proof has to say something about the tensors of a file, for example that a tensor lies inside the file or that two tensors don't overlap. For research only."
license: GPL-3.0-only
---

# safetensors-rattle

The reader and the writer of the Rust crate `safetensors` 0.8.0, with its names. The reader is proved to give, for any
bytes, what a written definition of the format gives: `Ok` exactly for the valid files, else the error. Each tensor's
data is the slice between its offsets.

It is research code, not audited. Don't use it in production.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `safetensors-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/safetensors-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "safetensors_rattle")
   local_path_override(module_name = "safetensors_rattle", path = "../safetensors-rattle")
   ```

3. Add `"@safetensors_rattle//safetensors"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build checks it.

## Call it

```rattle
use safetensors::{dtype_of, serialize, Dtype, SafeTensorError, SafeTensors, TensorView};

let st: SafeTensors = match SafeTensors::deserialize(&file) { Ok(st) => st, Err(e) => return };
for name in st.names() {                       // in the order of the offsets
    if let Ok(view) = st.tensor(name) {        // TensorNotFound if there is none
        let bytes: &[u8] = view.data();        // the slice that the header names
        let shape: &[usize] = view.shape();
        let kind: &[u8] = view.dtype().name(); // b"F32"
    }
}
let pairs: &Option<Vec<(String, String)>> = st.metadata().metadata();  // sorted by key
let view = TensorView::new(Dtype::F32, vec![1, 2], &weight)?;          // InvalidTensorView if the length is wrong
let file: Vec<u8> = serialize(vec![(String::from("weight"), view)], None)?;
```

These lines are from `example`, `tests/vector_test` and `bench`.

- `SafeTensorError` has no `Debug`, so match on it instead of calling `unwrap`.
- The metadata is a `Vec` of pairs sorted by key, not a `HashMap`. `serialize` takes it so.
- `serialize` takes a `Vec<(String, TensorView)>`. Two tensors with one name are written once, the last one.
- Missing: files on disk, memory maps, `sliced_data`, the `View` trait.

## Prove with it

| Word, in `Rattle.safetensors.specs` | Meaning |
|:--|:--|
| `read_metadata b` | The definition: the header's length and `Metadata`, or the error |
| `frame`, `parse`, `walk`, `ends` | Its steps: the length, the header, the layout, the end of the file |
| `walk 0 ts ≡ Ok end` | The tensors lie one after another from 0 to `end`, each as long as it needs |
| `size_of t` | A tensor's length in bytes from its type and shape, or the error |
| `views data ts`, `shown` | What `tensors` gives, as names, types, shapes and bytes |
| `find name ts` | What `tensor` looks up |
| `serialize ts meta` | The file that `serialize` writes |

`read_metadata` ensures `result ≡ specs.read_metadata buffer.now`. A `SafeTensors` value's invariant holds `fits : walk
0 metadata.tensors ≡ Ok (length data.now)`, which a proof reaches as `known.ranges.st-invariant.fits`.

The lemmas, in `Rattle.safetensors.specs.Lemmas.Layout`:

```
walk-inside : lo ≤ start → walk start ts ≡ Ok end → All (Inside lo end) ts
              -- each tensor: lo ≤ s ≤ e ≤ end, and size_of ≡ Ok (e - s)
walk-apart  : walk start (front ++ (p ∷ back)) ≡ Ok end → All (λ q. q.e ≤ p.s) front
              -- every tensor ends before a later one starts
walk-step, walk-ends, walk-later : one step of a walk
```

`example/proofs/Lib.antt` proves with `walk-inside` that a tensor never ends past the data. Start from it.

For a file that you wrote, `safetensors/lemmas/RoundTrip.antt` says what reading it gives:

```
round-trip       : Unique xs → Each Plain xs → MetaTexts meta → serialize xs meta ≡ Ok file
                   → (n md) × read_metadata file ≡ Ok (n, md) × md.metadata ≡ sorted_meta meta
                     × Perm (views (drop (8 + n) file) md.tensors) (shown xs)
round-trip-count : … → (n md) × read_metadata file ≡ Ok (n, md) × length md.tensors ≡ length xs
names-apart      : read_metadata b ≡ Ok (n, md) → Unique md.tensors
```

`Unique` is "no two names are the same", and `Plain` a UTF-8 name that is not `__metadata__`, with dimensions below
2^64. `write_checked` in the example uses `round-trip-count` with the contract of `deserialize`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
