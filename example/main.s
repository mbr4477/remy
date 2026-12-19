    .syntax unified
    .cpu cortex-m3
    .thumb

    .equ UART_TX, 0x40000000

    .section .vectors, "a"
    .word 0x20004000
    .word reset_handler

    .text
    .thumb_func
    .global reset_handler
reset_handler:
    ldr     r1, =UART_TX
    ldr     r0, =message
next:
    ldrb    r2, [r0], #1
    cmp     r2, #0
    beq     done
    strb    r2, [r1]
    b       next
done:
    b       done

message:
    .asciz  "Hello, emulator!\n"