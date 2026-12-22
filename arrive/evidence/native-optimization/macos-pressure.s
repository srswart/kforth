Lword0:
 stp x29, x30, [sp, #-16]!
 mov x29, sp
 sub sp, sp, #224
 stp x0, x2, [x29, #-16]
 stur w3, [x29, #-20]
 stur x19, [x29, #-32]
 stur x20, [x29, #-40]
 stur x21, [x29, #-48]
 stur x22, [x29, #-56]
 stur x23, [x29, #-64]
 stur x24, [x29, #-72]
 stur x25, [x29, #-80]
 stur x26, [x29, #-88]
 stur x27, [x29, #-96]
 stur x28, [x29, #-104]
 ldr w9, [x1, #0]
 str w9, [sp, #0]
 ldr w9, [x1, #4]
 str w9, [sp, #4]
 ldr w9, [x1, #8]
 str w9, [sp, #8]
 ldr w9, [x1, #12]
 mov w22, w9
 ldr w9, [x1, #16]
 mov w23, w9
 ldr w9, [x1, #20]
 mov w24, w9
 ldr w9, [x1, #24]
 mov w25, w9
 ldr w9, [x1, #28]
 mov w26, w9
 ldr w9, [x1, #32]
 mov w27, w9
 ldr w9, [x1, #36]
 mov w28, w9
 ldr w9, [x1, #40]
 mov w19, w9
 ldr w9, [x1, #44]
 mov w20, w9
L0_0:
