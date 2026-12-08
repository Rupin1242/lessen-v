# lessen-v

A RISC-V emulator written in Rust.

> **Status: early development.** The CPU core is being built up one instruction
> group at a time. It cannot run real programs yet, and the API may change
> without notice.
>
> Unknown or illegal instructions currently cause a panic instead of raising an
> exception.

## Goals

- Faithful implementation of the RISC-V ISA, verified against the official
  test suite
- Readable code that stays close to the specification
- Incremental growth from a minimal CPU toward a system capable of booting an OS

## Roadmap

- [ ] **RV32I** base integer instruction set
  - [x] Minimal CPU model (registers, PC, memory, fetch–decode–execute loop)
  - [x] `ADDI`
  - [x] Remaining I-type ALU instructions (`SLTI`, `SLTIU`, `XORI`, `ORI`, `ANDI`, `SLLI`, `SRLI`, `SRAI`)
  - [ ] R-type ALU instructions (`ADD`, `SUB`, `SLL`, `SLT`, `SLTU`, `XOR`, `SRL`, `SRA`, `OR`, `AND`)
  - [ ] Loads and stores
  - [ ] Branches and jumps
  - [ ] `LUI`, `AUIPC`
  - [ ] `FENCE`, `ECALL`, `EBREAK`
- [ ] Loading raw binaries and ELF files
- [ ] Passing [riscv-tests](https://github.com/riscv-software-src/riscv-tests)
- [ ] Extensions: M, Zicsr, privileged architecture (M/S/U modes), A, C
- [ ] RV64
- [ ] Booting [xv6-riscv](https://github.com/mit-pdos/xv6-riscv)

## Building

Requires a Rust toolchain that supports the 2024 edition (Rust 1.85 or later).

```sh
cargo build
cargo test
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
