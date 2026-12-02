package ode

// tableau stores float64 coefficients, converted to the state type at use.
type tableau struct {
	a                         [7][7]float64
	b, e, c                   [7]float64
	stages, order, errorOrder int
	fsal                      bool
}

// cashKarp is the six-stage 5(4) pair of src/cash_karp.rs.
var cashKarp = tableau{
	a: [7][7]float64{
		{},
		{1.0 / 5},
		{3.0 / 40, 9.0 / 40},
		{3.0 / 10, -9.0 / 10, 6.0 / 5},
		{-11.0 / 54, 5.0 / 2, -70.0 / 27, 35.0 / 27},
		{1631.0 / 55296, 175.0 / 512, 575.0 / 13824, 44275.0 / 110592, 253.0 / 4096},
	},
	b:      [7]float64{37.0 / 378, 0, 250.0 / 621, 125.0 / 594, 0, 512.0 / 1771},
	e:      [7]float64{-277.0 / 64512, 0, 6925.0 / 370944, -6925.0 / 202752, -277.0 / 14336, 277.0 / 7084},
	c:      [7]float64{0, 1.0 / 5, 3.0 / 10, 3.0 / 5, 1, 7.0 / 8},
	stages: 6, order: 5, errorOrder: 4,
}
