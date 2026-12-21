# Can a proposed word earn our trust?

These five exercises use public controls. No account, model weights or hosted calls are needed. Build the [trial helper](../../tests/synthesis/README.md) once from the checkout with `cargo build --release --locked --example synthesis_trial`. The [pilot report](../evaluations/phase-20d.md) records the separate private runs.

## 135 · Who can see which examples?

[ADV-SYNTH-005](../../arrive/systems/081-freecast-core/advances/ADV-SYNTH-005.md)

An ordinary Forth definition contains its instructions. A goal gives the solver a signature and evidence. The provider gets a request to **propose** instructions. The compiler decides whether they may run. Try this declaration in an empty `sample.kf`.

```forth
goal: adjust ( i32 -- i32 ) "add seven" using: +
    T{ 0 adjust -> 7 }T
    T{ 9 adjust -> 16 }T
    T{ 10 adjust -> 17 }T ;
```

On input 10, `8 +` produces 18. A repair can see that a shown example failed. What happens if a proposal passes both shown examples but fails the second assertion? Would changing from Chat Completions to Messages expose the value 16?

Run `cargo test --lib protocols_share_only_public_fields` and `python3 -m unittest discover -s tests/synthesis -p test_controls.py`.

<details>
<summary>Inspect the request boundary</summary>

Seed 42 withholds the middle example. The repair receives the previous proposal and the word `Withheld`. It receives no values or locations from that case. Both formats carry identical user content. Their system instructions occupy different fields. See `Request::public` in `src/synth/propose.rs` and `Protocol::encode` in `src/synth/model.rs`. A prose explanation or a second definition cannot become executable instructions merely by arriving inside the right JSON envelope.

</details>

## 136 · When does a solve cost a request?

[ADV-CORE-017](../../arrive/systems/081-freecast-core/advances/ADV-CORE-017.md)

In lesson 135, `using: +` gives enumeration one operator and no generated integer literals. The empty body leaves 10 untouched. Calling `+` without another operand underflows. A proposed literal is allowed during replay. Write `8 +` and `7 +` on separate lines in `bodies.txt`.

Run `kforth solve sample.kf --offline`, followed by `kforth solve sample.kf --offline --replay bodies.txt`. How many HTTP requests did each command send? Run `cargo test --test model` for the same boundary with a disposable local server. What happens if the server asks the client to redirect?

<details>
<summary>Count actual dispatches</summary>

Both commands send zero. Enumeration exhausts. Replay rejects 18, accepts 17 and saves `7 +`. A configured `--model` solve still tries enumeration first. Only an exhausted search can reach the provider. The client checks the external trust pin before reading a key. A redirect terminates the operation. The late-response test also sets cancellation while the request is outstanding and checks that the old solution still works. See `src/driver/provider.rs`.

</details>

## 137 · Design an oracle before seeing an answer

[ADV-HOSTS-017](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-017.md)

Suppose the intended operation is incrementing its argument. The only public example is `T{ 0 adjust -> 1 }T`. Compare `1+` with `drop 1`. On zero both leave 1. With 37 on the stack, one produces 38 and the other discards 37 and pushes 1.

Pick a different input that distinguishes these bodies. Why would an oracle containing only zero pass the wrong solution? Run `python3 -m unittest discover -s tests/synthesis -p test_trial.py`.

<details>
<summary>Check the mutant</summary>

For −6 the expected answer is −5, while `drop 1` gives 1. Require both the positive example and the faulty implementation to behave as predicted before sampling. A test generated from the same misunderstanding as the goal can still be wrong. The pilot therefore leaves independent human review open. See `validate` in `tests/synthesis/trial.py`.

</details>

## 138 · Can replay repair a bad score?

[ADV-HOSTS-018](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-018.md)

On the one-example goal in lesson 137, a proposal of `drop` fails stack checking. After repair, `1+` passes both the gate and the oracle. Now reverse the situation. The first proposal is `drop 1` and the next would have been `1+`. Which body should the scorer receive?

Run `python3 -m unittest discover -s tests/synthesis -p test_controls.py`. Compare the first-success rule with offline file replay, which ranks all supplied lines by length and then by input order.

<details>
<summary>Follow the winner</summary>

Model search stops at the first acceptance, so only `drop 1` is selected. The later proposal is never requested. The independent failure counts as one false acceptance. Giving the oracle another try would allow it to steer selection. `replay` regenerates the prompts, attempts, order, winner and judgment. A missing rejection or an extra reply invalidates the comparison. Timings are preserved separately.

</details>

## 139 · Which denominator changes the decision?

[ADV-HOSTS-019](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-019.md)

Consider 48 tasks. Run X accepts 30, including 29 correct. Run Y accepts 31, also including 29 correct. Both solve 29/48, about 60.4%. Calculate each false-accept rate. Would dividing wrong answers by 48 change the decision? Run `python3 -m unittest discover -s tests/synthesis -p test_report.py`.

<details>
<summary>Calculate the two rates</summary>

X has 1/30 wrong, about 3.3%. Y has 2/31 wrong, about 6.5%. Only X clears both thresholds, assuming complete evidence for the preregistered primary condition. Dividing by 48 would give Y about 4.2% and the wrong decision. With zero acceptances the risk rate is undefined. Missing primary runs or independent review keep host integration on hold. See `tests/synthesis/report.py`.

</details>
