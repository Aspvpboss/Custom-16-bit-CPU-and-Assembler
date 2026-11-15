# Basic Syntax (phase 1)


The preprocessor will do basic expensions of macros and include directives.
It will also add in @start file_name @end file_name

### Preprocessor Directives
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

arrays type
    .byte
    .word
    .float
    .ascii

.at address
.at #0x8000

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