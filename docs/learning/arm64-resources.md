# Who owns the buffer after a native call?

Read the two definitions below. Predict the stack and the first byte after `mark`. Then predict which operation fails if the call site uses the fourth line instead of the third.

```forth
: mark ( Buffer -- Buffer ) &mut 0 7 b! ;
: read-first ( Buffer -- i32 ) & 0 b@ nip ;
: main ( -- i32 ) 1 buffer clone mark drop read-first ;
\ Alternative call site: 1 buffer & >r mark r> drop read-first
```

The checker assigns values to stack slots and follows the owner and its loans across a call or a return-stack move. The native frame carries a 32-bit handle. The context owns the allocation behind it. Which two stack slots in this example refer to independent allocations?

Save the first three definitions as `/tmp/arm-owner.kf`. Run the example and the byte-scan fixture from the checkout:

```sh
cargo build --locked
exe=$(target/debug/kforth build /tmp/arm-owner.kf --target arm64-macos-direct) && "$exe"
target/debug/kforth test tests/fixtures/byte-span.kf --target arm64-macos-direct
```

In the scan fixture, the data bytes are `[0, 255, 42, 0]`. The class contains 0 and 255. Predict the return index and work charge for a scan starting at 0, then at 4. Finally, consider a native probe that changes a variable, emits a letter and divides by zero. What should the next tuple see?

[Worked trace and answers](arm64-resources-answers.md) · [Scorer qualification](../evaluations/arm64-resources.md)
