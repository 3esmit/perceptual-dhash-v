# perceptual-dhash-v

Vertical dHash in Rust for comparing image brightness changes from top to bottom.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-dhash-v.git perceptual-dhash-v
```

```rust
use perceptual_dhash_v::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_dhash_v::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The algorithm compares adjacent rows of an 8×9 grayscale thumbnail. A brighter pixel below sets a bit. Comparisons run left to right across each row.

## Implementation notes

Two slices of the same grayscale thumbnail, offset by eight bytes, pair each pixel with the one below it. The packer consumes those comparisons in ImageHash’s row order without allocating a difference matrix. The `VertGradient` implementation in `image_hasher` 3.1.1 packs columns first, so comparing the two layouts requires transposing its 8×8 bit grid.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 11.60 | 12.32 | 12.46 | 49.53 | 278.5 | 4.020× | 81,162 |
| 512×512 noise | 675.3 | 803.0 | 3439.8 | 2054.7 | 4615.0 | 2.559× | 1245.4 |
| 512×512 pattern | 689.3 | 762.3 | 1063.5 | 1494.6 | 4141.5 | 1.961× | 1311.8 |
| 640×480 noise | 760.2 | 872.2 | 2564.2 | 2715.8 | 5107.1 | 3.114× | 1146.5 |
| 1024×1024 noise | 2622.2 | 3352.7 | 8561.9 | 15,466 | 20,251 | 4.613× | 298.3 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 19.68 | 110.6 | 2.05 | 22.87 | 1.33 | 7.20 |
| 512×512 noise | 868.3 | 2589.0 | 3.12 | 24.74 | 2.39 | 8.49 |
| 512×512 pattern | 800.6 | 1954.1 | 2.99 | 24.75 | 2.27 | 8.49 |
| 640×480 noise | 983.0 | 3242.1 | 3.23 | 25.09 | 2.50 | 8.54 |
| 1024×1024 noise | 3141.0 | 13,362 | 6.02 | 30.81 | 5.30 | 12.27 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 8,312 | 4,712 | 7 / 0 | 4,760 | 40 |
| 512×512 noise | 786,432 | 290,440 | 266,344 | 7 / 0 | 266,392 | 40 |
| 512×512 pattern | 786,432 | 290,440 | 266,344 | 7 / 0 | 266,392 | 40 |
| 640×480 noise | 921,600 | 336,896 | 311,144 | 7 / 0 | 311,192 | 40 |
| 1024×1024 noise | 3,145,728 | 1,104,368 | 1,056,872 | 7 / 0 | 1,056,920 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 97.72 | 951.1 | 19.68 | 0 | 100.01% | 4058 | 0 | 0 |
| 512×512 noise | 1066.3 | 934.0 | 868.3 | 0 | 100.01% | 62 | 0 | 0 |
| 512×512 pattern | 958.7 | 983.8 | 800.6 | 0 | 99.63% | 65 | 0 | 1 |
| 640×480 noise | 1498.6 | 1007.7 | 983.0 | 0 | 100.01% | 57 | 0 | 0 |
| 1024×1024 noise | 3762.9 | 894.8 | 3141.0 | 0 | 100.01% | 14 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.05 | 1.27 | 132 | 3,240 |
| 512×512 noise | 2.68 | 3.12 | 2.34 | 132 | 20,952 |
| 512×512 pattern | 2.62 | 2.99 | 2.21 | 132 | 20,952 |
| 640×480 noise | 2.74 | 3.23 | 2.45 | 132 | 22,800 |
| 1024×1024 noise | 4.86 | 6.02 | 5.24 | 132 | 41,168 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 47.88 | 54.48 | 49.47 | 24.72 | yes |
| 512×512 noise | 1669.8 | 2831.1 | 1787.4 | 26.64 | yes |
| 512×512 pattern | 1375.9 | 1770.2 | 1457.4 | 26.63 | yes |
| 640×480 noise | 1620.7 | 2055.2 | 1670.0 | 26.97 | yes |
| 1024×1024 noise | 5605.3 | 7040.7 | 5877.3 | 32.69 | yes |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-dhash-v/blob/1d5504e94bdd4205961f554a50e720d01e007e84/LICENSE).
