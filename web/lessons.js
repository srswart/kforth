// Sources are run by the same browser interpreter and assertion runner as the capstone.
export const lessons = [
  {
    id: "stack",
    title: "Read the stack",
    outcome: "Predict what a line of Forth will leave behind.",
    intro:
      "A ticket costs 4 coins. A customer buys three. In Forth you write the values first, then the word that uses them. Read from left to right. The rightmost value on the stack is the top.",
    inside:
      "Numbers push values. A word declares how many values it takes. The checker can catch a missing operand before any arithmetic runs. Two integers in the wrong order still satisfy the subtraction word.",
    cells: [
      {
        title: "Price three tickets",
        prompt:
          "Run the line. Then remove the final `*` and run it again. Which run ends with two values?",
        source: "3 4 *",
        answer:
          "The numbers leave [3, 4]. Multiplication takes both and leaves [12]. Remove * and you can inspect the two operands. Every run begins with an empty stack.",
      },
      {
        title: "Leave a value for later",
        prompt:
          "A customer hands you 20 coins. Predict the whole stack, including the value underneath the calculation. Then append a minus sign to give change.",
        source: "20 3 4 *",
        answer:
          "Only the top two values participate in multiplication. The stack becomes [20, 12]. Appending - gives [8]. Replacing the line with `12 20 -` gives [-8].",
      },
      {
        title: "Make change in the other order",
        prompt:
          "The till now supplies price first and payment second. Edit the body so it returns payment minus price. The word `swap` exchanges the top two values. Use the exact-payment case to decide whether zero alone proves your answer.",
        source: "-",
        wrapper: [": change ( i32 i32 -- i32 )", ";"],
        checks:
          "test: payments\n  T{ 3 10 change -> 7 }T\n  T{ 8 20 change -> 12 }T\n  T{ 5 5 change -> 0 }T ;",
        answer:
          "Use `swap -`. For [3, 10], `swap` gives [10, 3] and subtraction gives [7]. Both operand orders pass the exact-payment case.",
      },
    ],
  },
  {
    id: "words",
    title: "Factor a word",
    outcome: "Name a small calculation and call it from a larger one.",
    intro:
      "The ticket booth charges 4 coins per ticket and a single booking fee of 2. Separate those two decisions so a reader can see where each one lives.",
    inside:
      "The checker starts each definition with its declared inputs and checks the types left at the semicolon. At runtime a call operates on those inputs. Values lower on the caller’s stack survive the call.",
    cells: [
      {
        title: "Give the price a name",
        prompt:
          "A colon opens a definition and a semicolon ends it. In the stack effect `( i32 -- i32 )`, the integer on the left is consumed and the integer on the right is returned. Predict the result for three tickets. Try five.",
        source: ": ticket-price ( i32 -- i32 ) 4 * ;\n3 ticket-price",
        answer:
          "Three tickets cost 12 coins and five cost 20. The constant price per ticket now has a single home in the body of `ticket-price`.",
      },
      {
        title: "Follow one word into another",
        prompt:
          "The first 99 is a receipt number. Predict both values that survive checkout. Then change the fee to 3 and compare.",
        source:
          ": ticket-price ( i32 -- i32 ) 4 * ;\n: checkout ( i32 -- i32 ) ticket-price 2 + ;\n99 3 checkout",
        answer:
          "The call starts above 99. Three becomes 12 in `ticket-price` and 14 in `checkout`, leaving [99, 14]. With the larger fee the final stack is [99, 15].",
      },
      {
        title: "Charge the fee once",
        prompt:
          "This checkout charges the fee before pricing the tickets. Repair it using `ticket-price`. Test one ticket, three tickets, and a call with a receipt number already on the stack.",
        source:
          ": ticket-price ( i32 -- i32 ) 4 * ;\n: checkout ( i32 -- i32 ) 2 + ticket-price ;",
        checks:
          "test: receipts\n  T{ 1 checkout -> 6 }T\n  T{ 3 checkout -> 14 }T\n  T{ 99 2 checkout -> 99 10 }T ;",
        answer:
          "Use `ticket-price 2 +` as the body of `checkout`. With one ticket the original computes (1 + 2) × 4 = 12. The repaired word computes 1 × 4 + 2 = 6.",
      },
    ],
  },
  {
    id: "decisions",
    title: "Test a decision",
    outcome: "Find a boundary mistake in a word with two possible outcomes.",
    intro:
      "The booth changes its policy. A subtotal below 12 pays a 2-coin fee. A subtotal of 12 or more pays no fee. Your word must decide what to do at exactly 12.",
    inside:
      "IF consumes a flag. The checker verifies the stack at the branch join. Either comparison in this lesson produces a valid flag and leaves one integer at the join. An assertion at the threshold distinguishes the two policies.",
    cells: [
      {
        title: "Keep the amount while inspecting it",
        prompt:
          "`dup` copies an integer. `<` compares the two integers on top and leaves a flag. Predict which two values survive. Change 8 to 12.",
        source: "8 dup 12 <",
        answer:
          "With 8, the stack is [8, -1]. The negative one means true. With 12, it is [12, 0]. The original amount remains underneath so a branch can use it.",
      },
      {
        title: "Try two passing examples",
        prompt:
          "`T{ input -> expected }T` compares the complete stacks. Run both assertions, then insert `T{ 12 charge -> 12 }T` before the semicolon. Which test reveals the mistake?",
        source:
          ": charge ( i32 -- i32 ) dup 12 <= IF 2 + THEN ;\ntest: fees\n  T{ 8 charge -> 10 }T\n  T{ 16 charge -> 16 }T ;",
        mode: "test",
        answer:
          "Both original examples pass. At 12, `<=` enters the branch and charges 14. The new assertion is the first one to exercise equality.",
      },
      {
        title: "Repair the threshold",
        prompt:
          "Change the comparison so the booth waives the fee starting at 12. The three receipts below test the values immediately below, at, and above the threshold.",
        source: ": charge ( i32 -- i32 ) dup 12 <= IF 2 + THEN ;",
        checks:
          "test: threshold\n  T{ 11 charge -> 13 }T\n  T{ 12 charge -> 12 }T\n  T{ 13 charge -> 13 }T ;",
        answer:
          "Change `<=` to `<`. `IF` takes the flag off the stack. At 11 the body adds 2. At 12 and 13 execution skips directly to `THEN`, leaving the original subtotal.",
      },
    ],
  },
  {
    id: "ownership",
    title: "Borrow an owner",
    outcome: "Read and edit an owned value while accounting for each loan.",
    intro:
      "A printed ticket has a label. A knotforth String owns its text. You can move the owner, borrow it to read or write, or explicitly clone an independent copy.",
    inside:
      "The checker tracks the identity of each loan and owner across stack shuffles, including transfers to the return stack. A conflicting use points to the active borrow. In this lesson each loan ends inside the word that created it.",
    cells: [
      {
        title: "What may dup copy?",
        prompt:
          'Run the integer example, then replace `7` with `"ADMIT" string`. The word `string` turns the literal into an owner. Try `clone` in place of `dup`. What does your choice promise?',
        source: "7 dup",
        answer:
          "The first run gives [7, 7]. The checker rejects duplicating the String owner. An explicit clone gives two independent owners.",
      },
      {
        title: "Follow a loan to the other stack",
        prompt:
          "The shared borrow `&` leaves the owner and a reference. `>R` moves the reference to the return stack. Predict the fate of `drop`. Then replace `drop` with `R> len nip`. `R>` retrieves the reference, `len` reads it, and `nip` discards the item underneath the length.",
        source: '"ADMIT" string & >R drop',
        answer:
          "The original drop would destroy the owner while its loan is still on the return stack. In the repair, len consumes that loan. The owner can then be dropped, leaving [5].",
      },
      {
        title: "Stamp the ticket",
        prompt:
          "Make `stamp` append one exclamation mark and return the owner. `push` takes an exclusive loan and a literal. Repair the shared loan below. `utf8@` reads one byte at a given index and 33 is the byte for !.",
        source: ': stamp ( String -- String ) & "!" push ;',
        checks:
          'test: tickets\n  T{ "" string stamp & len nip -> 1 }T\n  T{ "GO" string stamp & 0 utf8@ nip -> 71 }T\n  T{ "GO" string stamp & 2 utf8@ nip -> 33 }T ;',
        answer:
          'Use `&mut "!" push`. The exclusive loan permits mutation and `push` consumes it. The original owner remains as the result. The last two assertions inspect the preserved G and the appended !.',
      },
    ],
  },
  {
    id: "results",
    title: "Handle a typed result",
    outcome: "Tell a valid zero, malformed text, and a number outside the integer range apart.",
    intro: "A ticket booth reads a quantity from text. Zero is a valid entry. A mistyped quantity and a number too large to store need different replies.",
    inside: "Each constructor consumes its own payload. MATCH consumes one enum and places the active payload on the stack. knotforth checks every WHEN and checks that all arms rejoin with compatible stacks and loans.",
    cells: [
      {
        title: "Put a number in a variant",
        prompt: "Predict both stack entries. Replace the final two words with Ticket.SoldOut and run it again.",
        source: "enum: Ticket Count ( i32 ) SoldOut ( ) ;\n99 0 Ticket.Count",
        answer: "The receipt number stays underneath Ticket.Count(0). Ticket.SoldOut takes no payload and leaves the receipt number underneath it.",
      },
      {
        title: "Read three quantities",
        prompt: "The Text module is attached to this cell. Predict each result before running it. Try −2147483648 using an ASCII minus sign.",
        libraries: ["text"],
        source: 'use: Text\n: parse ( String -- DecimalResult ) & utf8-bytes nip parse-decimal-result ;\n"0" string parse\n"12x" string parse\n"2147483648" string parse',
        answer: "The first result carries the integer 0. The second carries InvalidSyntax because x is not a decimal digit. The third carries OutOfRange. The signed lower bound succeeds.",
      },
      {
        title: "Distinguish the two errors",
        prompt: "The booth uses 0 for accepted input, 1 for malformed input, and 2 for overflow. The nested match currently gives both errors the same reply. Repair it.",
        libraries: ["text"],
        source: "use: Text\n: reply ( Buffer -- i32 ) parse-decimal-result MATCH\n  WHEN DecimalResult.Ok drop 0\n  WHEN DecimalResult.Err MATCH\n    WHEN DecimalError.InvalidSyntax 1\n    WHEN DecimalError.OutOfRange 1\n  ENDMATCH\nENDMATCH ;",
        checks: 'test: replies\n  T{ "0" string & utf8-bytes nip reply -> 0 }T\n  T{ "12x" string & utf8-bytes nip reply -> 1 }T\n  T{ "2147483648" string & utf8-bytes nip reply -> 2 }T ;',
        answer: "Change the OutOfRange arm to 2. Deleting that arm instead makes the checker report the missing variant before it runs any example.",
      },
    ],
  },
  {
    id: "options",
    title: "Tell a missing score from zero",
    outcome: "Look up a score and choose when to use a fallback.",
    intro: "Red has joined the scoreboard with zero points. Blue has yet to join. What should each player see when they ask for their score?",
    inside: "IntMap.find returns one ?i32. MATCH consumes it. Only the Some arm receives a payload. For ?String that arm receives the owner, so an attempt to duplicate it fails during checking. Maps::tally uses the same match to increment a present count or start a missing count at one.",
    cells: [
      {
        title: "Look up two players",
        prompt: 'Predict both results. Then insert `"red" string tally` just after `one-entry` and run again. Which result changes?',
        libraries: ["maps"],
        source: 'use: Maps\n: score ( IntMap String -- ?i32 ) >r & r> IntMap.find nip ;\n: board ( -- IntMap ) "red" string 0 one-entry ;\nboard "red" string score\nboard "blue" string score',
        answer: "Red gives Some(0). Blue gives None. A tally for Red changes its stored count to one. Lookups use a shared loan and leave the scoreboard intact until score discards it with nip.",
      },
      {
        title: "Match an empty label",
        prompt: 'Predict the two lengths. Replace `""` with `"red"` and check again. What would happen if you inserted `dup` immediately before MATCH?',
        source: ': label-size ( ?String -- i32 )\n  MATCH WHEN Some & len nip WHEN None -1 ENDMATCH ;\n"" string some label-size\n?String.None label-size',
        answer: "An empty label has a String owner and length zero. An absent label enters the None arm and yields −1. Red gives 3. The checker rejects dup because copying a ?String could duplicate an owner.",
      },
      {
        title: "Keep the player's own value",
        prompt: "The input stack holds a fallback and an option. The word should use the fallback only when the option is empty. Predict which checks pass, then repair the Some arm. The same word must work for scores and labels.",
        wrapper: ["generic: value-or ( T ?T -- T )", ";"],
        source: "MATCH WHEN Some drop WHEN None ENDMATCH",
        checks: 'test: fallbacks\n  T{ 99 0 some value-or -> 0 }T\n  T{ 99 ?i32.None value-or -> 99 }T\n  T{ "guest" string "" string some value-or & len nip -> 0 }T ;',
        answer: "In the first check the Some arm starts with [99, 0]. Change drop to nip to discard 99 and keep 0. The None arm already has just the fallback. With strings, nip drops the guest label and leaves the present empty label.",
      },
    ],
  },
];
