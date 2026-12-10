# Basic Syntax (phase 1)



### Preprocessor Directives
##### The preprocessor will do basic expensions of macros and include directives.
It will also add in @start file_name @end file_name
```
// public
/* only use a @include or @macro once per line, will not work if uses multiple times on one line */ 
@include file_name
@macro macro_name macro_value

// non public, gets inserted automatically
@start file_name
@end file_name

```


### Directives
```
immediates
    #10
    #0xff
    #0b0000
    #0f3.14

arrays type
    .byte
    .word
    .float
    .ascii

.at address
.at #0x8000


loadi
load
str
push
mov

syscall
jmp
jmpif
cal
calif
ret

add
sub
mul
div
mod
cmp
and
nor
xor
ars
lrs
lls

fadd
fsub
fmul
fdiv
fsqrt
fcmp
fint
iflo

r0
r1
r2
r3
r4
r5
r6
r7
r8
sp - stack pointer
fp - frame pointer
pc - program counter 


f0
f1
f2
f3
f4
f5
f6
f7
f8

```

### Comments
```
// single line comment

/*
    multi
    line
    comment
*/

```


### Identifiers

```

label:
    // instructions 


label: .byte {#255, #255, #-127, #4}
label: .word {#65536, #1, #2, #4}
label: .ascii "string"

```


### Random Example 

```
label:
    mov r0, r2;
    mov r0 [r2];
    mov r0 [r2, r0];
    add r0, r1, r2;

label: .byte {#255, #255, #-127, #4}
label: .word {#65536, #1, #2, #4}
label: .ascii "string"

```