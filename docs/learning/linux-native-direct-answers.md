# Worked answers for the native call

The data stack progresses through `[3, 4]`, `[7]`, `[7, 7]` and `[49]`. The checker knows the word's effect. The command reads its result on the successful return path. The reference math fixture printed `49\n` on stdout, produced empty stderr and exited zero.

The output fixture printed `A\n` on stdout and `result: 7\n` on stderr, then exited zero. A test that compares just the final number would miss a regression that sent the number to stdout. The divide-by-zero fixture exited 101 with empty stdout and a diagnostic containing `division by zero`. All five cases passed on the Rust-native reference and on the Apple Silicon direct target. [Public fixtures and assertions](../../tests/linux_direct/commands.py)

At the assembly boundary the caller checks status before consuming the output slot. Putting 49 in the status register turns a correct calculation into a failed call. Initialize the output slot to a sentinel in the ABI test so a missing store can also be detected. To identify a built x86-64 program, inspect its ELF header for the 64-bit class and the x86-64 machine, then execute the copied program on the intended Linux host. The result 49 by itself cannot identify the emitter or prove loader compatibility. [Existing command entry](../../src/backend/arm64_macos/command.c)
