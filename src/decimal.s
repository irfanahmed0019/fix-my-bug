sub $32,%rsp
lea 31(%rsp),%rsi
movb $10,(%rsi)
mov $10,%ecx
1:
xor %edx,%edx
div %ecx
add $48,%dl
dec %rsi
mov %dl,(%rsi)
test %eax,%eax
jnz 1b
lea 32(%rsp),%rdx
sub %rsi,%rdx
mov $1,%edi
mov $1,%eax
syscall
xor %edi,%edi
cmp %rdx,%rax
setne %dil
mov $60,%eax
syscall
