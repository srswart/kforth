(line_comment) @comment
(comment) @comment
(string) @string
(number) @number
(effect) @type
(definition name: (word) @function)
":" @keyword
((word) @keyword
 (#match? @keyword "(?i)^(if|else|then|begin|while|repeat|until|again|export|use:|module:|;module|pub|record:|generic:|test:|law:|goal:|using:|loops:|requires[{]|ensures[{]|assume[{]|t[{]|[}]t|[}]|->|trap|;)$"))
((word) @function.builtin
 (#match? @function.builtin "(?i)^(dup|drop|nip|over|swap|rot|>r|r>|r@|len|emit|0=|&|&mut)$"))
((word) @operator
 (#match? @operator "^[-+*/=<>!@]$"))
