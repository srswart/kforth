# Executed ARM64 vocabulary

Each row gives the first observed call that reached the checked spelling and passed its independent result, trap and output oracle. Calls run in fixture order on a persistent store.

| Word | Fixture | Call | Expected result |
| --- | --- | --- | --- |
| `!` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `&` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `&mut` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `*` | [storage-work.kf](../../tests/fixtures/storage-work.kf) | `status` | `0` |
| `*/` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `50000 50000 100000 scaled` | `25000` |
| `*/mod` | [numbers.kf](../../examples/numbers.kf) | `50000 50000 1001 scale` | `-2497004` |
| `+` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `-` | [direct-branches.kf](../../tests/fixtures/direct-branches.kf) | `3 7 0 transfer` | `4` |
| `-rot` | [ranges.kf](../../examples/ranges.kf) | `0 octet` | `195` |
| `.` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `/` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `/mod` | [direct-branches.kf](../../tests/fixtures/direct-branches.kf) | `1 paired` | `-1` |
| `0<` | [direct.kf](../../tests/fixtures/direct.kf) | `-7 flag` | `-1` |
| `0<=` | [loops.kf](../../tests/fixtures/loops.kf) | `0 at-least-once` | `-1` |
| `0<>` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `0 set` | `0` |
| `0=` | [guard.kf](../../examples/guard.kf) | `0 share` | `0` |
| `0>` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `63 filters` | `0` |
| `0>=` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `0 nonnegative` | `-1` |
| `1+` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `1-` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `63 filters` | `0` |
| `2*` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `flags` | `-2` |
| `2+` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `2147483647 plus-pair` | `-2147483647` |
| `2-` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `-2147483648 minus-pair` | `2147483646` |
| `2/` | [direct.kf](../../tests/fixtures/direct.kf) | `-3 half` | `-2` |
| `2drop` | [direct-fields.kf](../../tests/fixtures/direct-fields.kf) | `100 discard-fields` | `0` |
| `2dup` | [direct.kf](../../tests/fixtures/direct.kf) | `7 3 copies` | `25` |
| `2over` | [stack.kf](../../examples/stack.kf) | `Copy-Pairs` | `3412` |
| `2swap` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `128 127 read-pixel` | `255` |
| `<` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `<=` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `2 2 at-most` | `-1` |
| `<>` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `4 4 different` | `0` |
| `=` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `4 4 same` | `-1` |
| `>` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `0 -1 above` | `-1` |
| `>=` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `2 2 at-least` | `-1` |
| `>r` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `@` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `current` | `7` |
| `abs` | [direct.kf](../../tests/fixtures/direct.kf) | `-2147483648 bottom` | `-2147483648` |
| `and` | [numbers.kf](../../examples/numbers.kf) | `125 timer` | `205255` |
| `append` | [text-work.kf](../../tests/fixtures/text-work.kf) | `65536 grow` | `2097152` |
| `b!` | [storage-work.kf](../../tests/fixtures/storage-work.kf) | `0 budget` | `101` |
| `b@` | [storage-work.kf](../../tests/fixtures/storage-work.kf) | `status` | `0` |
| `bcopy` | [ranges.kf](../../examples/ranges.kf) | `0 octet` | `195` |
| `bspan` | [byte-span.kf](../../tests/fixtures/byte-span.kf) | `0 from` | `2` |
| `buffer` | [storage-work.kf](../../tests/fixtures/storage-work.kf) | `0 budget` | `101` |
| `channel` | [direct-channels.kf](../../tests/fixtures/direct-channels.kf) | `refill` | `2` |
| `clone` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `63 copies` | `255` |
| `close` | [direct-channels.kf](../../tests/fixtures/direct-channels.kf) | `refill` | `2` |
| `cr` | [format.kf](../../examples/format.kf) | `report` | `7` |
| `crc32` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `131070 reads` | `32` |
| `depth` | [direct-tasks.kf](../../tests/fixtures/direct-tasks.kf) | `8 private-depth` | `18` |
| `drop` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `dup` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `emit` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `128 127 read-pixel` | `255` |
| `execute` | [output.kf](../../tests/fixtures/output.kf) | `65 66 pair` | `65` |
| `false` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `flags` | `-2` |
| `grayscale` | [direct-bindings.kf](../../tests/fixtures/direct-bindings.kf) | `independent` | `255178` |
| `height` | [direct-bindings.kf](../../tests/fixtures/direct-bindings.kf) | `dimensions` | `512` |
| `invert` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `128 127 read-pixel` | `255` |
| `join` | [direct-tasks.kf](../../tests/fixtures/direct-tasks.kf) | `total` | `500` |
| `len` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `131070 reads` | `32` |
| `lshift` | [invalid-shift.kf](../../tests/fixtures/invalid-shift.kf) | `31 shift-by` | `-2147483648` |
| `max` | [direct.kf](../../tests/fixtures/direct.kf) | `-100 clamp` | `-3` |
| `min` | [direct.kf](../../tests/fixtures/direct.kf) | `-100 clamp` | `-3` |
| `mod` | [direct.kf](../../tests/fixtures/direct.kf) | `-17 5 remainder` | `-2` |
| `negate` | [direct.kf](../../tests/fixtures/direct.kf) | `5 mirror` | `-9` |
| `nip` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `no-visits` | `0` |
| `or` | [direct.kf](../../tests/fixtures/direct.kf) | `5 mirror` | `-9` |
| `over` | [direct-records.kf](../../tests/fixtures/direct-records.kf) | `stack-pairs` | `1212` |
| `push` | [direct-fields.kf](../../tests/fixtures/direct-fields.kf) | `project` | `10` |
| `r>` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `r@` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `recv` | [direct-channels.kf](../../tests/fixtures/direct-channels.kf) | `refill` | `2` |
| `red` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `128 127 read-pixel` | `255` |
| `rot` | [direct-branches.kf](../../tests/fixtures/direct-branches.kf) | `3 7 0 transfer` | `4` |
| `rshift` | [direct.kf](../../tests/fixtures/direct.kf) | `-1 31 right` | `1` |
| `sample` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `128 127 read-pixel` | `255` |
| `send` | [direct-channels.kf](../../tests/fixtures/direct-channels.kf) | `refill` | `2` |
| `spawn` | [direct-tasks.kf](../../tests/fixtures/direct-tasks.kf) | `total` | `500` |
| `string` | [binding-work.kf](../../tests/fixtures/binding-work.kf) | `131070 reads` | `32` |
| `swap` | [algorithm-work.kf](../../tests/fixtures/algorithm-work.kf) | `7 traverse` | `10` |
| `take-buffer` | [storage-work.kf](../../tests/fixtures/storage-work.kf) | `status` | `0` |
| `true` | [vocabulary.kf](../../tests/fixtures/vocabulary.kf) | `flags` | `-2` |
| `tuck` | [stack.kf](../../examples/stack.kf) | `Weave` | `2121` |
| `u<` | [numbers.kf](../../examples/numbers.kf) | `-1 2 unsigned?` | `0` |
| `u>` | [direct.kf](../../tests/fixtures/direct.kf) | `-1 2 order` | `-1` |
| `utf8-bytes` | [ranges.kf](../../examples/ranges.kf) | `0 encoded-octet` | `195` |
| `utf8-prefix` | [ranges.kf](../../examples/ranges.kf) | `0 prefix-size` | `0` |
| `utf8@` | [ranges.kf](../../examples/ranges.kf) | `1 text-octet` | `169` |
| `width` | [direct-bindings.kf](../../tests/fixtures/direct-bindings.kf) | `dimensions` | `512` |
| `within` | [direct.kf](../../tests/fixtures/direct.kf) | `-1 -2 2 span` | `-1` |
| `xor` | [numbers.kf](../../examples/numbers.kf) | `0 bits` | `2147483642` |
