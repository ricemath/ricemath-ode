package ode

type mat3[T Float] [3][3]T

// radauCoef holds the derived Radau IIA constants: nodes c, matrix a, its inverse b, the real eigenvalue
// gamma, the similarity t with inverse ti, the 2 by 2 block cb and the Lagrange weights l0 at zero.
type radauCoef[T Float] struct {
	c     [3]T
	a, b  mat3[T]
	gamma T
	t, ti mat3[T]
	cb    [2][2]T
	l0    [3]T
}

func radauOthers[T Float](c [3]T, j int) (first, second T) {
	switch j {
	case 0:
		return c[1], c[2]
	case 1:
		return c[0], c[2]
	}
	return c[0], c[1]
}

func radauApply[T Float](m *mat3[T], v [3]T) [3]T {
	var r [3]T
	for i := range 3 {
		r[i] = T(T(m[i][0]*v[0])+T(m[i][1]*v[1])) + T(m[i][2]*v[2])
	}
	return r
}

func radauMul[T Float](x, y *mat3[T]) mat3[T] {
	var r mat3[T]
	for k := range 3 {
		col := radauApply(x, [3]T{y[0][k], y[1][k], y[2][k]})
		for i := range 3 {
			r[i][k] = col[i]
		}
	}
	return r
}

func radauCross[T Float](u, v [3]T) [3]T {
	return [3]T{T(u[1]*v[2]) - T(u[2]*v[1]), T(u[2]*v[0]) - T(u[0]*v[2]), T(u[0]*v[1]) - T(u[1]*v[0])}
}

func radauDot[T Float](u, v [3]T) T {
	return T(T(u[0]*v[0])+T(u[1]*v[1])) + T(u[2]*v[2])
}

func radauDet[T Float](m *mat3[T]) T { return radauDot(m[0], radauCross(m[1], m[2])) }

func radauInv[T Float](m *mat3[T]) mat3[T] {
	d := radauDet(m)
	c0, c1, c2 := radauCross(m[1], m[2]), radauCross(m[2], m[0]), radauCross(m[0], m[1])
	return mat3[T]{
		{c0[0] / d, c1[0] / d, c2[0] / d},
		{c0[1] / d, c1[1] / d, c2[1] / d},
		{c0[2] / d, c1[2] / d, c2[2] / d},
	}
}

func radauRealRoot[T Float](p, q, r T) T {
	three := T(3)
	x := p
	for range 200 {
		f := T(T(T(T(x-p)*x)+q)*x) - r
		df := T(T(T(three*x)-T(T(2)*p))*x) + q
		step := f / df
		x -= step
		if abs(step) <= T(epsilon[T]()*abs(x)) {
			break
		}
	}
	return x
}

func radauPickPair[T Float](w [3][3]T) (lo, hi int) {
	size := func(a, b int) T {
		c := radauCross(w[a], w[b])
		return radauDot(c, c)
	}
	s01, s02, s12 := size(0, 1), size(0, 2), size(1, 2)
	if s01 >= s02 && s01 >= s12 {
		return 0, 1
	}
	if s02 >= s12 {
		return 0, 2
	}
	return 1, 2
}

func newRadauCoef[T Float]() radauCoef[T] {
	s6 := sqrt(T(6))
	c := [3]T{(T(4) - s6) / T(10), (T(4) + s6) / T(10), 1}
	third := T(1) / T(3)
	var a mat3[T]
	for i := range 3 {
		for j := range 3 {
			p, q := radauOthers(c, j)
			cj, x := c[j], c[i]
			cubic := T(T(T(x*x)*x) * third)
			quad := T(T(T(T(p+q)*x)*x) * T(0.5))
			num := T(cubic-quad) + T(T(p*q)*x)
			a[i][j] = num / T(T(cj-p)*T(cj-q))
		}
	}
	b := radauInv(&a)
	tr := T(b[0][0]+b[1][1]) + b[2][2]
	minor := func(i, j int) T { return T(b[i][i]*b[j][j]) - T(b[i][j]*b[j][i]) }
	gamma := radauRealRoot(tr, T(minor(0, 1)+minor(0, 2))+minor(1, 2), radauDet(&b))
	shifted := b
	for i := range 3 {
		shifted[i][i] = b[i][i] - gamma
	}
	var cols [3][3]T
	for j := range 3 {
		cols[j] = [3]T{shifted[0][j], shifted[1][j], shifted[2][j]}
	}
	ka, kb := radauPickPair(cols)
	ra, rb := radauPickPair([3][3]T(shifted))
	u := radauCross(shifted[ra], shifted[rb])
	wa, wb := cols[ka], cols[kb]
	t := mat3[T]{{u[0], wa[0], wb[0]}, {u[1], wa[1], wb[1]}, {u[2], wa[2], wb[2]}}
	ti := radauInv(&t)
	tb := radauMul(&ti, &b)
	d := radauMul(&tb, &t)
	var l0 [3]T
	for i := range 3 {
		p, q := radauOthers(c, i)
		l0[i] = T(p*q) / T(T(c[i]-p)*T(c[i]-q))
	}
	return radauCoef[T]{c: c, a: a, b: b, gamma: gamma, t: t, ti: ti, cb: [2][2]T{{d[1][1], d[1][2]}, {d[2][1], d[2][2]}}, l0: l0}
}

func (k *radauCoef[T]) basis(theta T) [3]T {
	var w [3]T
	for j := range 3 {
		p, q := radauOthers(k.c, j)
		cj := k.c[j]
		w[j] = T(T(theta*T(theta-p))*T(theta-q)) / T(T(cj*T(cj-p))*T(cj-q))
	}
	return w
}
