	.text
	.file	"example2.cc"
	.globl	main                            # -- Begin function main
	.p2align	4, 0x90
	.type	main,@function
main:                                   # @main
	.cfi_startproc
# %bb.0:
	movl	$0, -4(%rsp)
	movl	$1, -12(%rsp)
	movl	$2, -8(%rsp)
	movl	-8(%rsp), %eax
	addl	-12(%rsp), %eax
	movl	%eax, -12(%rsp)
	movl	-12(%rsp), %eax
	retq
.Lfunc_end0:
	.size	main, .Lfunc_end0-main
	.cfi_endproc
                                        # -- End function
	.ident	"Ubuntu clang version 18.1.3 (1ubuntu1)"
	.section	".note.GNU-stack","",@progbits
