	.file	"ricemath_ode-libm.adb"
	.text
	.align 2
	.globl	ricemath_ode__libm__scalbn
	.type	ricemath_ode__libm__scalbn, @function
ricemath_ode__libm__scalbn:
.LFB2:
	.cfi_startproc
	cmpl	$1023, %edi
	jle	.L2
	mulsd	.LC0(%rip), %xmm0
	leal	-1023(%rdi), %eax
	cmpl	$1023, %eax
	jle	.L4
	mulsd	.LC0(%rip), %xmm0
	subl	$2046, %edi
	movl	$1023, %eax
	cmpl	%eax, %edi
	cmovg	%eax, %edi
.L3:
	addl	$1023, %edi
	salq	$52, %rdi
	movq	%rdi, %xmm1
	mulsd	%xmm1, %xmm0
	ret
.L2:
	cmpl	$-1022, %edi
	jge	.L3
	mulsd	.LC1(%rip), %xmm0
	leal	969(%rdi), %eax
	cmpl	$-1022, %eax
	jge	.L5
	mulsd	.LC1(%rip), %xmm0
	addl	$1938, %edi
	movl	$-1022, %eax
	cmpl	%eax, %edi
	cmovl	%eax, %edi
	jmp	.L3
.L4:
	movl	%eax, %edi
	jmp	.L3
.L5:
	movl	%eax, %edi
	jmp	.L3
	.cfi_endproc
.LFE2:
	.size	ricemath_ode__libm__scalbn, .-ricemath_ode__libm__scalbn
	.align 2
	.globl	ricemath_ode__libm__scalbn__2
	.type	ricemath_ode__libm__scalbn__2, @function
ricemath_ode__libm__scalbn__2:
.LFB3:
	.cfi_startproc
	cmpl	$127, %edi
	jle	.L7
	mulss	.LC2(%rip), %xmm0
	leal	-127(%rdi), %eax
	cmpl	$127, %eax
	jle	.L9
	mulss	.LC2(%rip), %xmm0
	subl	$254, %edi
	movl	$127, %eax
	cmpl	%eax, %edi
	cmovg	%eax, %edi
.L8:
	addl	$127, %edi
	sall	$23, %edi
	movd	%edi, %xmm1
	mulss	%xmm1, %xmm0
	ret
.L7:
	cmpl	$-126, %edi
	jge	.L8
	mulss	.LC3(%rip), %xmm0
	leal	102(%rdi), %eax
	cmpl	$-126, %eax
	jge	.L10
	mulss	.LC3(%rip), %xmm0
	addl	$204, %edi
	movl	$-126, %eax
	cmpl	%eax, %edi
	cmovl	%eax, %edi
	jmp	.L8
.L9:
	movl	%eax, %edi
	jmp	.L8
.L10:
	movl	%eax, %edi
	jmp	.L8
	.cfi_endproc
.LFE3:
	.size	ricemath_ode__libm__scalbn__2, .-ricemath_ode__libm__scalbn__2
	.section	.rodata
.LC10:
	.ascii	"ricemath_ode-libm.adb"
	.zero	1
	.text
	.align 2
	.globl	ricemath_ode__libm__exp
	.type	ricemath_ode__libm__exp, @function
ricemath_ode__libm__exp:
.LFB4:
	.cfi_startproc
	subq	$8, %rsp
	.cfi_def_cfa_offset 16
	movq	%xmm0, %rax
	shrq	$32, %rax
	movl	%eax, %edx
	shrl	$31, %edx
	andl	$2147483647, %eax
	cmpl	$1082532650, %eax
	jbe	.L12
	ucomisd	%xmm0, %xmm0
	jp	.L11
	comisd	.LC5(%rip), %xmm0
	ja	.L31
	movsd	.LC6(%rip), %xmm1
	comisd	%xmm0, %xmm1
	ja	.L32
.L16:
	movslq	%edx, %rdx
	leaq	half.1(%rip), %rax
	movapd	%xmm0, %xmm1
	mulsd	.LC7(%rip), %xmm1
	addsd	(%rax,%rdx,8), %xmm1
	movsd	.LC8(%rip), %xmm2
	ucomisd	%xmm1, %xmm2
	jb	.L28
	ucomisd	.LC9(%rip), %xmm1
	jb	.L28
	cvttsd2sil	%xmm1, %edi
	jmp	.L21
.L31:
	mulsd	.LC0(%rip), %xmm0
	jmp	.L11
.L12:
	cmpl	$1071001154, %eax
	ja	.L33
	cmpl	$1043333120, %eax
	jbe	.L34
	movapd	%xmm0, %xmm4
	pxor	%xmm3, %xmm3
	movl	$0, %edi
	jmp	.L23
.L33:
	movl	%edx, %edi
	xorl	$1, %edi
	subl	%edx, %edi
	cmpl	$1072734897, %eax
	ja	.L16
.L21:
	pxor	%xmm3, %xmm3
	cvtsi2sdl	%edi, %xmm3
	movapd	%xmm3, %xmm1
	mulsd	.LC11(%rip), %xmm1
	movapd	%xmm0, %xmm4
	subsd	%xmm1, %xmm4
	mulsd	.LC12(%rip), %xmm3
	movapd	%xmm4, %xmm0
	subsd	%xmm3, %xmm0
.L23:
	movapd	%xmm0, %xmm2
	mulsd	%xmm0, %xmm2
	movapd	%xmm2, %xmm1
	mulsd	.LC14(%rip), %xmm1
	subsd	.LC15(%rip), %xmm1
	mulsd	%xmm2, %xmm1
	addsd	.LC16(%rip), %xmm1
	mulsd	%xmm2, %xmm1
	subsd	.LC17(%rip), %xmm1
	mulsd	%xmm2, %xmm1
	addsd	.LC18(%rip), %xmm1
	mulsd	%xmm2, %xmm1
	movapd	%xmm0, %xmm2
	subsd	%xmm1, %xmm2
	mulsd	%xmm2, %xmm0
	movsd	.LC19(%rip), %xmm1
	subsd	%xmm2, %xmm1
	divsd	%xmm1, %xmm0
	subsd	%xmm3, %xmm0
	addsd	%xmm4, %xmm0
	addsd	.LC13(%rip), %xmm0
	testl	%edi, %edi
	jne	.L35
.L11:
	addq	$8, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 8
	ret
.L28:
	.cfi_restore_state
	movl	$98, %esi
	leaq	.LC10(%rip), %rdi
	call	__gnat_rcheck_CE_Overflow_Check@PLT
.L34:
	addsd	.LC13(%rip), %xmm0
	jmp	.L11
.L35:
	call	ricemath_ode__libm__scalbn
	jmp	.L11
.L32:
	pxor	%xmm0, %xmm0
	jmp	.L11
	.cfi_endproc
.LFE4:
	.size	ricemath_ode__libm__exp, .-ricemath_ode__libm__exp
	.align 2
	.globl	ricemath_ode__libm__exp__2
	.type	ricemath_ode__libm__exp__2, @function
ricemath_ode__libm__exp__2:
.LFB5:
	.cfi_startproc
	subq	$8, %rsp
	.cfi_def_cfa_offset 16
	movd	%xmm0, %eax
	movl	%eax, %edx
	shrl	$31, %edx
	andl	$2147483647, %eax
	cmpl	$1118743631, %eax
	jbe	.L37
	cmpl	$2139095040, %eax
	ja	.L36
	cmpl	$1118925335, %eax
	seta	%sil
	movl	%edx, %ecx
	andl	$1, %ecx
	xorl	$1, %ecx
	testb	%cl, %sil
	jne	.L54
	cmpl	$1120924084, %eax
	seta	%al
	testb	%dl, %al
	jne	.L55
.L40:
	movslq	%edx, %rdx
	leaq	half.0(%rip), %rax
	movaps	%xmm0, %xmm1
	mulss	.LC21(%rip), %xmm1
	addss	(%rax,%rdx,4), %xmm1
	movss	.LC22(%rip), %xmm2
	ucomiss	%xmm1, %xmm2
	jb	.L51
	ucomiss	.LC23(%rip), %xmm1
	jb	.L51
	cvttss2sil	%xmm1, %edi
	jmp	.L45
.L54:
	mulss	.LC2(%rip), %xmm0
	jmp	.L36
.L37:
	cmpl	$1051816472, %eax
	ja	.L56
	cmpl	$956301312, %eax
	jbe	.L57
	movaps	%xmm0, %xmm2
	mulss	%xmm0, %xmm2
	movaps	%xmm2, %xmm1
	mulss	.LC26(%rip), %xmm1
	addss	.LC27(%rip), %xmm1
	mulss	%xmm2, %xmm1
	movaps	%xmm0, %xmm3
	subss	%xmm1, %xmm3
	movaps	%xmm0, %xmm1
	mulss	%xmm3, %xmm1
	movss	.LC28(%rip), %xmm2
	subss	%xmm3, %xmm2
	divss	%xmm2, %xmm1
	addss	%xmm1, %xmm0
	addss	.LC29(%rip), %xmm0
.L36:
	addq	$8, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 8
	ret
.L56:
	.cfi_restore_state
	movl	%edx, %edi
	xorl	$1, %edi
	subl	%edx, %edi
	cmpl	$1065686418, %eax
	ja	.L40
.L45:
	pxor	%xmm2, %xmm2
	cvtsi2ssl	%edi, %xmm2
	movaps	%xmm2, %xmm1
	mulss	.LC24(%rip), %xmm1
	subss	%xmm1, %xmm0
	mulss	.LC25(%rip), %xmm2
	movaps	%xmm0, %xmm1
	subss	%xmm2, %xmm1
	movaps	%xmm1, %xmm4
	mulss	%xmm1, %xmm4
	movaps	%xmm4, %xmm3
	mulss	.LC26(%rip), %xmm3
	addss	.LC27(%rip), %xmm3
	mulss	%xmm4, %xmm3
	movaps	%xmm1, %xmm4
	subss	%xmm3, %xmm4
	mulss	%xmm4, %xmm1
	movss	.LC28(%rip), %xmm3
	subss	%xmm4, %xmm3
	divss	%xmm3, %xmm1
	subss	%xmm2, %xmm1
	addss	%xmm1, %xmm0
	addss	.LC29(%rip), %xmm0
	testl	%edi, %edi
	je	.L36
	call	ricemath_ode__libm__scalbn__2
	jmp	.L36
.L51:
	movl	$149, %esi
	leaq	.LC10(%rip), %rdi
	call	__gnat_rcheck_CE_Overflow_Check@PLT
.L57:
	addss	.LC29(%rip), %xmm0
	jmp	.L36
.L55:
	pxor	%xmm0, %xmm0
	jmp	.L36
	.cfi_endproc
.LFE5:
	.size	ricemath_ode__libm__exp__2, .-ricemath_ode__libm__exp__2
	.section	.rodata
	.align 8
	.type	half.0, @object
	.size	half.0, 8
half.0:
	.long	1056964608
	.long	-1090519040
	.align 16
	.type	half.1, @object
	.size	half.1, 16
half.1:
	.long	0
	.long	1071644672
	.long	0
	.long	-1075838976
	.globl	ricemath_ode__libm_E
	.data
	.align 2
	.type	ricemath_ode__libm_E, @object
	.size	ricemath_ode__libm_E, 2
ricemath_ode__libm_E:
	.zero	2
	.section	.rodata.cst8,"aM",@progbits,8
	.align 8
.LC0:
	.long	0
	.long	2145386496
	.align 8
.LC1:
	.long	0
	.long	56623104
	.section	.rodata.cst4,"aM",@progbits,4
	.align 4
.LC2:
	.long	2130706432
	.align 4
.LC3:
	.long	209715200
	.section	.rodata.cst8
	.align 8
.LC5:
	.long	-17155601
	.long	1082535490
	.align 8
.LC6:
	.long	-718458799
	.long	-1064875760
	.align 8
.LC7:
	.long	1697350398
	.long	1073157447
	.align 8
.LC8:
	.long	-1
	.long	1105199103
	.align 8
.LC9:
	.long	2097151
	.long	-1042284544
	.align 8
.LC11:
	.long	-18874368
	.long	1072049730
	.align 8
.LC12:
	.long	897137782
	.long	1038760431
	.align 8
.LC13:
	.long	0
	.long	1072693248
	.align 8
.LC14:
	.long	1925096656
	.long	1046886249
	.align 8
.LC15:
	.long	-976065551
	.long	1052491073
	.align 8
.LC16:
	.long	-1356472788
	.long	1058100842
	.align 8
.LC17:
	.long	381599123
	.long	1063698796
	.align 8
.LC18:
	.long	1431655742
	.long	1069897045
	.align 8
.LC19:
	.long	0
	.long	1073741824
	.section	.rodata.cst4
	.align 4
.LC21:
	.long	1069066811
	.align 4
.LC22:
	.long	1325400063
	.align 4
.LC23:
	.long	-822083584
	.align 4
.LC24:
	.long	1060205056
	.align 4
.LC25:
	.long	901758606
	.align 4
.LC26:
	.long	-1154133483
	.align 4
.LC27:
	.long	1042983567
	.set	.LC28,.LC19+4
	.align 4
.LC29:
	.long	1065353216
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
