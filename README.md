# mlscpu

You can find a full writeup on `mlscpu` at: [`silentoxygen`](https://silentoxygen.com/posts/002-mlscpu-blog/)

`mlscpu` is a command-line tool for displaying detailed CPU information on **macOS**, inspired by the Linux [`lscpu`](https://man7.org/linux/man-pages/man1/lscpu.1.html) utility.

It aims to provide a familiar, structured, and human-readable CPU report for macOS users — especially those coming from Linux or working in cross-platform environments.

---

## Motivation

On Linux, `lscpu` provides a single, well-structured view of CPU topology, caches, and capabilities.  
On macOS, the same information is scattered across multiple commands such as `sysctl`, `uname`, and `system_profiler`.

---

## Features

- `lscpu`-style aligned and sectioned output  
- Works on **Intel** and **Apple Silicon (arm64)** Macs  
- Graceful handling of macOS-specific limitations (missing fields shown as `N/A`)  
- Uses native macOS system interfaces (`sysctl`, `uname`)  
- Written in **Rust** as a single, self-contained binary  

---

## Installation

### Build from source

You’ll need a recent Rust toolchain installed.

```bash
git clone https://github.com/silentoxygen/mlscpu.git
cd mlscpu
cargo build --release
```

The binary will be available at:

```bash
target/release/mlscpu
```

(Optional) Install it system-wide:

```bash
cp target/release/mlscpu /usr/local/bin/
```

---

## Usage

Run the tool directly:

```bash
mlscpu
```

### Example output (Apple Silicon)

```text
Architecture:            arm64
  CPU op-mode(s):        64-bit
  Byte Order:            Little Endian
CPU(s):                  8
  On-line CPU(s) list:   0,1,2,3,4,5,6,7
Vendor ID:               Apple
  Model name:            Apple M1
    CPU family:          N/A
    Model:               N/A
    Thread(s) per core:  1
    Core(s) per socket:  8
    Socket(s):           1
    Stepping:            N/A
    Flags:               N/A
Virtualization features:
  Hypervisor vendor:     Apple (Hypervisor.framework)
  Virtualization type:   supported
Caches (sum of all):
  L1d:                   64 KiB
  L1i:                   128 KiB
  L2:                    4096 KiB
  L3:                    N/A
NUMA:
  NUMA node(s):          N/A
Vulnerabilities:
  Status:                N/A (not reported like Linux lscpu)
```

---

## Notes on macOS vs Linux

macOS does not expose all CPU details in the same way Linux does:

- NUMA topology and vulnerability data are not available  
- CPU frequency reporting is limited or unavailable on Apple Silicon  
- Some `machdep.cpu.*` fields exist only on Intel Macs  

Where data is unavailable, `mlscpu` reports `N/A` instead of misleading values.

---

## Project Status

`mlscpu` future improvements may include:

- JSON output mode  
- Better cache/topology reporting on Apple Silicon  
- Homebrew formula  
- Cross-platform support (Linux passthrough / Windows backend)  
