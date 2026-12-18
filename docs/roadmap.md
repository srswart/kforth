# kforth roadmap

The prototype implements the language through **6B**. **6C is next**. It builds on the integer flags from 6B and the ownership checks already used by straight-line words.

| Phase | Objective | Status |
| --- | --- | --- |
| 6A | Traditional word naming, comments and stack manipulation | Complete |
| 6B | Integer arithmetic, comparisons, flags and bitwise logic | Complete |
| 6C | Conditional execution with ownership checking | Next |
| 6D | Structured loops and checked return-stack operations | Planned |
| 6E | Console output and a standard library written in kforth | Planned |
| 7 | Typed variables, constants, buffers and managed memory | Planned |
| 8 | Dictionary extension, execution tokens and compile-time programming | Planned |
| 9 | Expanded Rust crate integration | Planned |

The [Phase 6 design record](tech-direction/phase-6.md) links the working examples and lessons and lists open design questions. The [language contract](tech-direction/prototype-contract.md) describes what runs today. The [ARRIVE implementation plan](../arrive/implementation-plan.yaml) tracks individual advances as they are scheduled.
