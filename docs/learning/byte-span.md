# Where does a byte scan stop?

A bowling request may end with spaces, tabs, carriage returns or line feeds. A valid body can fill its 1 MiB buffer with those bytes. The scorer previously executed 57 checked instructions for every trailing space. With `bspan`, knotforth checks the two shared loans and the integer offset at compile time. At runtime it checks the 256-byte class length and the offset, then inspects bytes under the per-call buffer-work allowance.

A nonzero table entry means “skip this byte.” In `[0, 255, 42, 0]`, select 0 and 255. Starting at offset 1, the scan inspects 255, advances to 2, inspects 42 and returns 2. The caller still owns the buffers and can read 42. Classic Forth lets a word walk an address and count. Here the runtime obtains each length from a checked owner, and the returned integer is an offset into that owner.

## Exercise

Predict the returned offset and buffer-work charge when starting at 2, 3 and 4. Would a class table of length 255 be usable at EOF? Try including form feed in the JSON class and predict what the parser would accept.

```sh
kforth test tests/fixtures/byte-span.kf
kforth test tests/fixtures/byte-span.kf --target wasm-direct
```

[Worked answers](byte-span-answers.md) · [Runnable fixture](../../tests/fixtures/byte-span.kf)
