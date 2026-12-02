package ode

const maxInt = int(^uint(0) >> 1)

func matrixLen[T Float](a []T, n int) error {
	if n <= 0 {
		return &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	if n > maxInt/n {
		return &InvalidInputError{Name: "a", Reason: "matrix size overflows int"}
	}
	return checkLen("a", a, n*n)
}

func checkFactors[T Float](a []T, n int, pivots []int) error {
	if err := matrixLen(a, n); err != nil {
		return err
	}
	return checkPivots(pivots, n, -1)
}

func checkPivots(pivots []int, n, kl int) error {
	if err := checkLen("pivots", pivots, n); err != nil {
		return err
	}
	for j, p := range pivots[:n] {
		if p < 0 || p >= n || (kl >= 0 && (p < j || p-j > kl)) {
			reason := "each pivot must be less than n"
			if kl >= 0 {
				reason = "each pivot must be in its column band"
			}
			return &InvalidInputError{Name: "pivots", Reason: reason}
		}
	}
	return nil
}

// LuFactor stores P A = L U in a row-major n by n matrix, with unit L diagonal.
// Entries retain matrix units; multipliers are dimensionless. Only leading storage changes.
// Errors are InvalidInputError for n, a, pivots in order, then SingularMatrixError for a zero pivot.
func LuFactor[T Float](a []T, n int, pivots []int) error {
	if err := matrixLen(a, n); err != nil {
		return err
	}
	if err := checkLen("pivots", pivots, n); err != nil {
		return err
	}
	for col := range n {
		largest, p := T(0), col
		for r := col; r < n; r++ {
			if abs(a[r*n+col]) > largest {
				largest, p = abs(a[r*n+col]), r
			}
		}
		pivots[col] = p
		if largest == 0 {
			return &SingularMatrixError{Column: col}
		}
		for c := range n {
			a[col*n+c], a[p*n+c] = a[p*n+c], a[col*n+c]
		}
		for r := col + 1; r < n; r++ {
			lower := a[r*n+col] / a[col*n+col]
			a[r*n+col] = lower
			for c := col + 1; c < n; c++ {
				a[r*n+c] = a[r*n+c] - T(lower*a[col*n+c])
			}
		}
	}
	return nil
}

// LuSolve replaces b with x in A x = b using LuFactor factors and swaps.
// The unit of x is the unit of b divided by the unit of A.
// InvalidInputError checks n, a, pivots length and range, then b; factors must have nonzero diagonal.
func LuSolve[T Float](a []T, n int, pivots []int, b []T) error {
	if err := checkFactors(a, n, pivots); err != nil {
		return err
	}
	if err := checkLen("b", b, n); err != nil {
		return err
	}
	for i, p := range pivots[:n] {
		b[i], b[p] = b[p], b[i]
	}
	for i := range n {
		s := b[i]
		for j := 0; j < i; j++ {
			s = s - T(a[i*n+j]*b[j])
		}
		b[i] = s
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i]
		for j := i + 1; j < n; j++ {
			s = s - T(a[i*n+j]*b[j])
		}
		b[i] = s / a[i*n+i]
	}
	return nil
}

// BandLen returns (2 kl + ku + 1) n entries, saturating at the largest int.
// Lengths are counts, without physical units. Negative sizes return the saturation value.
// It returns no error; n = 0 returns zero even if the column width saturates.
func BandLen(n, kl, ku int) int {
	if n == 0 {
		return 0
	}
	if n < 0 || kl < 0 || ku < 0 {
		return maxInt
	}
	if kl > (maxInt-1)/2 || ku > maxInt-1-2*kl {
		return maxInt
	}
	w := 2*kl + ku + 1
	if n > maxInt/w {
		return maxInt
	}
	return n * w
}

func bandShape[T Float](ab []T, n, kl, ku int) (int, error) {
	if n <= 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	size := BandLen(n, kl, ku)
	if err := checkLen("ab", ab, size); err != nil {
		return 0, err
	}
	return size / n, nil
}

// BandLuFactor stores band factors P A = L U with partial pivoting.
// A[i,j] is ab[j*w+kl+ku+i-j], w = 2 kl + ku + 1; first kl slots hold fill.
// Entries retain matrix units; multipliers are dimensionless. Errors check n, ab, pivots,
// then report SingularMatrixError at a zero pivot. Earlier multipliers are not swapped.
func BandLuFactor[T Float](ab []T, n, kl, ku int, pivots []int) error {
	w, err := bandShape(ab, n, kl, ku)
	if err != nil {
		return err
	}
	if err = checkLen("pivots", pivots, n); err != nil {
		return err
	}
	for j := range n {
		clear(ab[j*w : j*w+kl])
	}
	d := kl + ku
	for j := range n {
		below := min(kl, n-1-j)
		start := j*w + d
		largest, offset := T(0), 0
		for r := 0; r <= below; r++ {
			if abs(ab[start+r]) > largest {
				largest, offset = abs(ab[start+r]), r
			}
		}
		pivots[j] = j + offset
		if largest == 0 {
			return &SingularMatrixError{Column: j}
		}
		ab[start], ab[start+offset] = ab[start+offset], ab[start]
		for r := 1; r <= below; r++ {
			ab[start+r] = ab[start+r] / ab[start]
		}
		for shift := 1; shift <= min(d, n-1-j); shift++ {
			other := (j+shift)*w + d - shift
			ab[other], ab[other+offset] = ab[other+offset], ab[other]
			for r := 1; r <= below; r++ {
				ab[other+r] = ab[other+r] - T(ab[start+r]*ab[other])
			}
		}
	}
	return nil
}

func bandFactors[T Float](ab []T, n, kl, ku int, pivots []int) (int, error) {
	w, err := bandShape(ab, n, kl, ku)
	if err != nil {
		return 0, err
	}
	return w, checkPivots(pivots, n, kl)
}

// BandLuSolve replaces b with x in A x = b from BandLuFactor factors.
// The unit of x is the unit of b divided by that of A. InvalidInputError checks
// n, ab, pivots, b in order; invalid input leaves b unchanged.
func BandLuSolve[T Float](ab []T, n, kl, ku int, pivots []int, b []T) error {
	w, err := bandFactors(ab, n, kl, ku, pivots)
	if err != nil {
		return err
	}
	if err = checkLen("b", b, n); err != nil {
		return err
	}
	d := kl + ku
	for j, p := range pivots[:n] {
		b[j], b[p] = b[p], b[j]
		for r := 1; r <= min(kl, n-1-j); r++ {
			b[j+r] = b[j+r] - T(ab[j*w+d+r]*b[j])
		}
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i]
		for shift := 1; shift <= min(d, n-1-i); shift++ {
			s = s - T(ab[(i+shift)*w+d-shift]*b[i+shift])
		}
		b[i] = s / ab[i*w+d]
	}
	return nil
}

// LuDet returns det(A) = product(U[i,i]) times the swap signs, in matrix units to power n.
// InvalidInputError checks n, a, then pivots; trailing storage is ignored.
func LuDet[T Float](a []T, n int, pivots []int) (T, error) {
	if err := checkFactors(a, n, pivots); err != nil {
		return 0, err
	}
	det := T(1)
	for i, p := range pivots[:n] {
		det = det * a[i*n+i]
		if p != i {
			det = -det
		}
	}
	return det, nil
}

// LuSolveTranspose replaces b with x in A^T x = b, solving U^T then L^T and reversing swaps.
// The unit of x is the unit of b divided by that of A. InvalidInputError checks n, a, pivots, b;
// SingularMatrixError identifies a zero U diagonal.
func LuSolveTranspose[T Float](a []T, n int, pivots []int, b []T) error {
	if err := checkFactors(a, n, pivots); err != nil {
		return err
	}
	if err := checkLen("b", b, n); err != nil {
		return err
	}
	for i := range n {
		d := a[i*n+i]
		if d == 0 {
			return &SingularMatrixError{Column: i}
		}
		b[i] = b[i] / d
		for j := i + 1; j < n; j++ {
			b[j] = b[j] - T(a[i*n+j]*b[i])
		}
	}
	for i := n - 1; i >= 0; i-- {
		for j := 0; j < i; j++ {
			b[j] = b[j] - T(a[i*n+j]*b[i])
		}
	}
	for i := n - 1; i >= 0; i-- {
		p := pivots[i]
		b[i], b[p] = b[p], b[i]
	}
	return nil
}

// BandLuDet returns det(A) = product(U[i,i]) times the swap signs, in matrix units to power n.
// InvalidInputError checks n, ab, then pivots and their column bands; trailing storage is ignored.
func BandLuDet[T Float](ab []T, n, kl, ku int, pivots []int) (T, error) {
	w, err := bandFactors(ab, n, kl, ku, pivots)
	if err != nil {
		return 0, err
	}
	det := T(1)
	for i, p := range pivots[:n] {
		det = det * ab[i*w+kl+ku]
		if p != i {
			det = -det
		}
	}
	return det, nil
}

// MatrixNorm1 returns max_j sum_i |A[i,j]| in matrix units, summing in row order.
// InvalidInputError checks n and a. Trailing entries are ignored.
func MatrixNorm1[T Float](a []T, n int) (T, error) {
	if err := matrixLen(a, n); err != nil {
		return 0, err
	}
	norm := T(0)
	for j := range n {
		sum := T(0)
		for i := range n {
			sum += abs(a[i*n+j])
		}
		if sum > norm {
			norm = sum
		}
	}
	return norm, nil
}

// LuRcond1 estimates 1/(anorm * norm1(inv(A))) with at most five Hager rounds.
// The result is dimensionless and is an upper estimate; unscaled arithmetic may overflow.
// InvalidInputError checks factors, finite nonnegative anorm, then 2 n work entries.
// SingularMatrixError identifies a zero diagonal. Zero anorm returns zero after validation.
func LuRcond1[T Float](a []T, n int, pivots []int, anorm T, work []T) (T, error) {
	if err := checkFactors(a, n, pivots); err != nil {
		return 0, err
	}
	if !isFinite(anorm) || anorm < 0 {
		return 0, &InvalidInputError{Name: "anorm", Reason: "must be finite and nonnegative"}
	}
	if err := checkLen("work", work, 2*n); err != nil {
		return 0, err
	}
	if anorm == 0 {
		return 0, nil
	}
	y, z := work[:n], work[n:2*n]
	previous, est := n, T(0)
	for round := 0; round < 5; round++ {
		clear(y)
		if previous == n {
			for i := range y {
				y[i] = 1 / fromLen[T](n)
			}
		} else {
			y[previous] = 1
		}
		if err := LuSolve(a, n, pivots, y); err != nil {
			return 0, err
		}
		est = 0
		for i, v := range y {
			est += abs(v)
			z[i] = -1
			if v >= 0 {
				z[i] = 1
			}
		}
		if err := LuSolveTranspose(a, n, pivots, z); err != nil {
			return 0, err
		}
		j, largest := 0, T(0)
		for i, v := range z {
			if abs(v) > largest {
				j, largest = i, abs(v)
			}
		}
		if round > 0 && largest <= z[previous] {
			break
		}
		previous = j
	}
	if est == 0 {
		return 0, nil
	}
	return 1 / T(anorm*est), nil
}
