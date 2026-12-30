# Shared optimization · worked answers

| Source action | Data stack, top at right | Steps spent |
| --- | --- | ---: |
| `3 7` | 3 7 | 2 |
| `swap` | 7 3 | 3 |
| `-` | 4 | 4 |
| `drop` | empty | 5 |
| call `forty`, execute `40` | 40 | 7 |
| `2` | 40 2 | 8 |
| `+` | 42 | 9 |

1. Subtraction consumes 3 as its right operand. The reversed expectation fails the compiled assertion. At level one the only remaining physical computation in this word materializes 42. The nine logical charges include the call and its body. At a limit of eight the last addition reports its original byte.
2. In `1 0 / drop`, division must run. With two steps its charge fails before division runs. With three steps division reports its zero divisor. Dropping the result would only occur after a successful divide.
3. The hidden incoming depth, the inlined call's data prefix and the callee's local prefix add together. A saved return-stack value contributes zero. The nested depth fixture returns 12.
4. The proven count 13 can become a machine immediate. A mutable cell could contain 32 or −1. The guard raises the knotforth shift error in either case. Masking 32 to zero would incorrectly return 1.

Run `cargo test --lib optimizer::` for the physical instruction count, corrupt lowering controls and bounded call tree. Each native target's [boundary and disassembly evidence](../../arrive/evidence/shared-optimization) records both paths through a conditional, the dynamic shift guard and the two-call contract location. The [performance report](../evaluations/shared-optimization.md) compares a full xorshift loop against the Rust-backed compiler.
