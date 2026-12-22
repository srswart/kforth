# Tagged enum answers

**A valid zero.** With `[99, Reply.Count(0)]`, MATCH consumes the reply and enters Count with `[99, 0]`. Then `nip` drops the fallback and leaves `[0]`. With `[99, Reply.Empty]`, the empty arm starts with `[99]` and leaves it alone. Removing that arm produces `missing WHEN for Empty` even on source that only calls the Count constructor.

**The decimal exercise (T79).** Zero reaches the success arm as the integer 0. Both bad inputs reach the error arm carrying a DecimalError. The inner MATCH consumes it. Both error variants have empty payloads, so their arms push the desired status codes 1 and 2. Returning 1 from both arms type-checks and fails the overflow cases. Omitting OutOfRange fails at ENDMATCH before the first assertion runs.

**The owned reply (D79).** The declaration permits a String in Reply.Text, so a value typed Reply cannot be duplicated. The decision holds for Reply.Empty too. In the [runnable answer](tagged-reply.kf), the Text arm receives the sole String owner. `& len` consumes its temporary loan and leaves the owner below the length. `nip` then consumes the owner. The Empty arm pushes 0. Both arms leave one integer. Try holding a loan with `& >r` before calling size to see the conflicting move.
