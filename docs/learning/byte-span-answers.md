# Byte scan answers

| Start | Returned offset | Inspected bytes | Work charge |
| ---: | ---: | --- | ---: |
| 2 | 2 | 42 | 1 |
| 3 | 4 | 0 | 1 |
| 4 | 4 | none | 0 |

The class length must be 256 even at EOF. The first nonmember costs one inspected byte and stays available at the returned offset. The `tight` fixture reaches a nonmember with three bytes of work left and succeeds. With two it traps. Treating the return value as a count also fails the offset-3 example.

JSON permits exactly 9, 10, 13 and 32. Selecting the whole range 9 through 13 also accepts vertical tab and form feed. The downstream exact-reply fixture checks 400 for both after an otherwise valid game, then checks successful reuse of the same instance. [Measured scorer evidence](../evaluations/direct-owned-exports.md#parser-repair)
