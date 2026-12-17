	.file	"ricemath_ode.adb"
	.text
	.align 2
	.globl	ricemath_ode__error_kindH
	.type	ricemath_ode__error_kindH, @function
ricemath_ode__error_kindH:
.LFB2:
	.cfi_startproc
	movl	(%rsi), %edx
	movl	4(%rsi), %eax
	cmpl	%eax, %edx
	jg	.L2
	subl	%edx, %eax
	cmpl	$3, %eax
	jg	.L3
.L2:
	movl	$0, %edx
	movl	$0, %eax
.L4:
	leaq	error_kindG.0(%rip), %rcx
	cltq
	movslq	%edx, %rdx
	movzbl	(%rcx,%rax), %eax
	movzbl	(%rcx,%rdx), %edx
	addl	%eax, %edx
	movslq	%edx, %rax
	imulq	$1717986919, %rax, %rax
	sarq	$33, %rax
	leal	(%rax,%rax,4), %ecx
	movl	%edx, %eax
	subl	%ecx, %eax
	ret
.L3:
	movzbl	4(%rdi), %edx
	leal	0(,%rdx,8), %ecx
	movl	%ecx, %edi
	subl	%edx, %edi
	movslq	%edi, %rax
	imulq	$715827883, %rax, %rax
	sarq	$33, %rax
	movl	%edi, %esi
	sarl	$31, %esi
	subl	%esi, %eax
	leal	(%rax,%rax,2), %esi
	sall	$2, %esi
	movl	%edi, %eax
	subl	%esi, %eax
	addl	%edx, %ecx
	movslq	%ecx, %rdx
	imulq	$715827883, %rdx, %rdx
	sarq	$33, %rdx
	leal	(%rdx,%rdx,2), %esi
	sall	$2, %esi
	subl	%esi, %ecx
	movl	%ecx, %edx
	jmp	.L4
	.cfi_endproc
.LFE2:
	.size	ricemath_ode__error_kindH, .-ricemath_ode__error_kindH
	.align 2
	.globl	ricemath_ode__statsIP
	.type	ricemath_ode__statsIP, @function
ricemath_ode__statsIP:
.LFB3:
	.cfi_startproc
	movl	$0, (%rdi)
	movl	$0, 4(%rdi)
	movl	$0, 8(%rdi)
	movl	$0, 12(%rdi)
	movl	$0, 16(%rdi)
	ret
	.cfi_endproc
.LFE3:
	.size	ricemath_ode__statsIP, .-ricemath_ode__statsIP
	.section	.rodata
	.align 16
	.type	error_kindG.0, @object
	.size	error_kindG.0, 16
error_kindG.0:
	.byte	0
	.byte	0
	.byte	0
	.byte	0
	.byte	0
	.byte	1
	.byte	0
	.byte	4
	.byte	0
	.byte	0
	.byte	3
	.byte	2
	.zero	4
	.globl	ricemath_ode__error_kindN
	.align 8
	.type	ricemath_ode__error_kindN, @object
	.size	ricemath_ode__error_kindN, 8
ricemath_ode__error_kindN:
	.byte	1
	.byte	14
	.byte	33
	.byte	47
	.byte	63
	.byte	78
	.zero	2
	.globl	ricemath_ode__error_kindS
	.align 32
	.type	ricemath_ode__error_kindS, @object
	.size	ricemath_ode__error_kindS, 77
ricemath_ode__error_kindS:
	.ascii	"INVALID_INPUTSTEP_SIZE_TOO_SMALLTOO_MANY_STEPSNON_FINITE_VAL"
	.ascii	"UESINGULAR_MATRIX"
	.globl	ricemath_ode__default_atol_c64
	.align 8
	.type	ricemath_ode__default_atol_c64, @object
	.size	ricemath_ode__default_atol_c64, 8
ricemath_ode__default_atol_c64:
	.long	-1598689907
	.long	1051772663
	.globl	ricemath_ode__default_rtol_c64
	.align 8
	.type	ricemath_ode__default_rtol_c64, @object
	.size	ricemath_ode__default_rtol_c64, 8
ricemath_ode__default_rtol_c64:
	.long	-755914244
	.long	1062232653
	.globl	ricemath_ode__version
	.align 8
	.type	ricemath_ode__version, @object
	.size	ricemath_ode__version, 8
ricemath_ode__version:
	.ascii	"0.1.1"
	.zero	3
	.globl	ricemath_ode_E
	.data
	.align 2
	.type	ricemath_ode_E, @object
	.size	ricemath_ode_E, 2
ricemath_ode_E:
	.zero	2
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
