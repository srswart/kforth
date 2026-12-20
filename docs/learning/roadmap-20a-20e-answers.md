# Worked answers · Before Phase 21

[Return to the exercises](roadmap-20a-20e.md). Each output block records one fresh `cargo run --locked --offline --quiet -- repl` run on the Phase 20 compiler at `884d013`, with errors shown in order. These are public teaching controls. Keep them separate from the private synthesis evaluation.

## Answer A

```text
[ 42 ]
[ 42, 3 ]
division by zero
[ 42, 3 ]
```

UTF-8 uses one byte for `h` and two for `é`. The shared loan ends at `len` and `nip` removes the owner below the length. The [runtime](../../src/runtime/mod.rs) rejects division by zero. The last committed stack survives. A test must start both expressions with empty stacks and roll back even successful effects. Otherwise a passing write could make the next case pass by accident.

## Answer B

```text
ok
[ 5, 0 ]
[ 5, 0, -1, 0 ]
```

| Token | Data | Return |
| --- | --- | --- |
| Start | 5 0 10 | empty |
| `>r` | 5 0 | 10 |
| `max` | 5 | 10 |
| `r>` | 5 10 | empty |
| `min` | 5 | empty |

With reversed bounds, `max(7, 10)` is 10 and `min(10, 0)` is 0. A precondition would reject that call before the body. A law assumption would simply discard the draw. Reduce `(7, 10, 0)` to `(0, 1, 0)`. Reducing the 1 again would destroy the violation. The existing [Numeric module](../../stdlib/numeric.kf) orders its bounds first.

## Answer C

```text
ok
ok
[ 0, 0 ]
[ 0, 0, 5, 0 ]
```

`drop` removes the high bound, then `nip` removes the input value. Returning the lower bound always satisfies a range-only law for ordered bounds. It handles −3 by coincidence. Require an input already in range to remain unchanged and values outside to land on the nearest endpoint. Enumeration may use only shown observations. A withheld example can reject a candidate later. An independent oracle can expose a word the gate accepted.

## Answer D

```text
[ 60 ]
[ 60, 3, 6, 4 ]
```

Integer division truncates. Both trials solve 29/48, about 60.42%. One false accept among 30 is about 3.33%. Two among 31 is about 6.45%, which exceeds the proposed limit. Using 2/48 would incorrectly allow the second trial. For small counts, compare `100 × wrong ≤ 5 × accepted` with a separate check for zero accepted. This also avoids rounding 5.9% down to a passing 5%. See the [decision sheet](../tech-direction/synthesis-evaluation.md#decision-sheet).

## Answer E

```text
ok
ok
[ 5 ]
Session reset
ok
ok
[ 3 ]
```

The first call increments 4. The second decrements it. The text of `use-it` and the name and effect of its dependency match. The dependency’s behavior changed. Recheck the candidate with the current scope and run examples, contracts, laws and backend comparison again. A constrained device needs an independently trusted statement about the intended environment. A digest alone identifies bytes.
