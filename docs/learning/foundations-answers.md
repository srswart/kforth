# Foundations · Worked traces

Try the [live exercises](foundations.md) first. Each challenge uses the real knotforth checker and executable assertions.

1. **Read the stack.** With price 3 and payment 10 the till supplies [3, 10]. Subtraction alone gives −7. Insert `swap` first to obtain [10, 3], then subtract to get 7. Exact payment gives zero with either body. Predict which mistake a test with equal operands would miss.
2. **Factor a word.** Three tickets at four coins cost 12. Apply the fee afterward, giving 14. The repair is `: checkout ( i32 -- i32 ) ticket-price 2 + ;`. With a receipt number of 99 below two tickets, the complete result is [99, 10]. Predict the result of moving `2 +` ahead of the call.
3. **Test a decision.** The first two cases, 8 and 16, pass with either `<` or `<=`. At 12, the second comparison charges 14. Replace it with `<`. At that boundary the flag is zero, IF consumes it and the untouched 12 reaches THEN. For a new threshold of 20, choose the three neighboring subtotals that would expose the same defect.
4. **Borrow an owner.** `"ADMIT" string & >R drop` leaves the loan on the return stack at the point where the checker rejects the owner’s destruction. Retrieve the reference with `R>` and read the length with `len`. The loan ends and `nip` can discard the owner, leaving 5. To stamp a label, use `: stamp ( String -- String ) &mut "!" push ;`. Which assertion proves that the first byte of “GO” survived?
5. **Handle a typed result.** The success arm receives an integer, including a valid zero. The error arm receives a DecimalError. Match it again to distinguish a bad digit from overflow. [Worked traces](tagged-enum-answers.md)
6. **Tell a missing score from zero.** Red starts with `Some(0)` and Blue with `None`. In `value-or`, matching the first leaves the fallback underneath the score. Use `nip` to keep zero. Matching the second leaves just the fallback. Try the same repair with an empty String. Which owner survives? [Scoreboard traces](option-answers.md)
7. **Transfer to the bowling lab.** A roll can return −2 and still change the stored pin count to 11. Test both the result and the count before accepting the proposal. [Bowling traces and repairs](bowling-notebook.md#compare-your-answers)

The [course replay](../../tests/learning_path.py) runs all eighteen foundation cells, repairs the six challenge bodies and checks navigation on a phone-sized offline page and a desktop static site. The [capstone replay](../../tests/notebook.py) executes the emitted module and downloaded project independently. With the browser prerequisites and debug CLI installed, run:

```sh
python3 web/build.py
python3 tests/learning_path.py
python3 tests/notebook.py
```
