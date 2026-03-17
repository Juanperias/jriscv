.global _start

.text

_start:
   addi a1, zero, 'H'
   addi a0, zero, 1

   sb a1, 0(a0)
   
   addi a1, zero, 'O'
   
   sb a1, 1(a0)
   
   addi a1, zero, 'L'
   

   sb a1, 2(a0)

   addi a1, zero, 'A'

   sb a1, 3(a0)

   addi a1, zero, 0
   sb a1, 4(a0)

   ecall

   addi a2, zero, 20
   addi a2, a2, -40
