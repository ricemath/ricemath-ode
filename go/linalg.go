package ode

const maxInt = int(^uint(0) >> 1)

func matrixLen[T Float](a []T, n int) error {
 if n <= 0 { return &InvalidInputError{Name:"n",Reason:"must be positive"} }
 if n > maxInt/n { return &InvalidInputError{Name:"a",Reason:"matrix size overflows int"} }
 return checkLen("a",a,n*n)
}

func checkFactors[T Float](a []T,n int,pivots []int) error {
 if err := matrixLen(a,n); err != nil { return err }
 return checkPivots(pivots,n,-1)
}

func checkPivots(pivots []int,n,kl int) error {
 if err := checkLen("pivots",pivots,n); err != nil { return err }
 for j,p := range pivots[:n] {
  if p < 0 || p >= n || (kl >= 0 && (p < j || p-j > kl)) {
   reason := "each pivot must be less than n"
   if kl >= 0 { reason = "each pivot must be in its column band" }
   return &InvalidInputError{Name:"pivots",Reason:reason}
  }
 }
 return nil
}

// LuFactor stores P A = L U in a row-major n by n matrix, with unit L diagonal.
// Entries retain matrix units; multipliers are dimensionless. Only leading storage changes.
// Errors are InvalidInputError for n, a, pivots in order, then SingularMatrixError for a zero pivot.
func LuFactor[T Float](a []T,n int,pivots []int) error {
 if err := matrixLen(a,n); err != nil { return err }
 if err := checkLen("pivots",pivots,n); err != nil { return err }
 for col := range n {
  largest,p := T(0),col
  for r:=col; r<n; r++ {
   if abs(a[r*n+col]) > largest { largest,p = abs(a[r*n+col]),r }
  }
  pivots[col] = p
  if largest == 0 { return &SingularMatrixError{Column:col} }
  for c:=range n { a[col*n+c],a[p*n+c] = a[p*n+c],a[col*n+c] }
  for r:=col+1; r<n; r++ {
   lower := a[r*n+col]/a[col*n+col]
   a[r*n+col] = lower
   for c:=col+1; c<n; c++ { a[r*n+c] = a[r*n+c]-T(lower*a[col*n+c]) }
  }
 }
 return nil
}

// LuSolve replaces b with x in A x = b using LuFactor factors and swaps.
// The unit of x is the unit of b divided by the unit of A.
// InvalidInputError checks n, a, pivots length and range, then b; factors must have nonzero diagonal.
func LuSolve[T Float](a []T,n int,pivots []int,b []T) error {
 if err := checkFactors(a,n,pivots); err != nil { return err }
 if err := checkLen("b",b,n); err != nil { return err }
 for i,p:=range pivots[:n] { b[i],b[p] = b[p],b[i] }
 for i:=range n {
  s:=b[i]
  for j:=0; j<i; j++ { s = s-T(a[i*n+j]*b[j]) }
  b[i] = s
 }
 for i:=n-1; i>=0; i-- {
  s:=b[i]
  for j:=i+1; j<n; j++ { s = s-T(a[i*n+j]*b[j]) }
  b[i] = s/a[i*n+i]
 }
 return nil
}

// BandLen returns (2 kl + ku + 1) n entries, saturating at the largest int.
// Lengths are counts, without physical units. Negative sizes return the saturation value.
// It returns no error; n = 0 returns zero even if the column width saturates.
func BandLen(n,kl,ku int) int {
 if n == 0 { return 0 }
 if n < 0 || kl < 0 || ku < 0 { return maxInt }
 if kl > (maxInt-1)/2 || ku > maxInt-1-2*kl { return maxInt }
 w:=2*kl+ku+1
 if n > maxInt/w { return maxInt }
 return n*w
}

func bandShape[T Float](ab []T,n,kl,ku int)(int,error) {
 if n <= 0 { return 0,&InvalidInputError{Name:"n",Reason:"must be positive"} }
 size:=BandLen(n,kl,ku)
 if err:=checkLen("ab",ab,size); err!=nil { return 0,err }
 return size/n,nil
}

// BandLuFactor stores band factors P A = L U with partial pivoting.
// A[i,j] is ab[j*w+kl+ku+i-j], w = 2 kl + ku + 1; first kl slots hold fill.
// Entries retain matrix units; multipliers are dimensionless. Errors check n, ab, pivots,
// then report SingularMatrixError at a zero pivot. Earlier multipliers are not swapped.
func BandLuFactor[T Float](ab []T,n,kl,ku int,pivots []int) error {
 w,err:=bandShape(ab,n,kl,ku)
 if err!=nil { return err }
 if err=checkLen("pivots",pivots,n); err!=nil { return err }
 for j:=range n { clear(ab[j*w:j*w+kl]) }
 d:=kl+ku
 for j:=range n {
  below:=min(kl,n-1-j)
  start:=j*w+d
  largest,offset:=T(0),0
  for r:=0; r<=below; r++ {
   if abs(ab[start+r])>largest { largest,offset=abs(ab[start+r]),r }
  }
  pivots[j]=j+offset
  if largest==0 { return &SingularMatrixError{Column:j} }
  ab[start],ab[start+offset]=ab[start+offset],ab[start]
  for r:=1; r<=below; r++ { ab[start+r]=ab[start+r]/ab[start] }
  for shift:=1; shift<=min(d,n-1-j); shift++ {
   other:=(j+shift)*w+d-shift
   ab[other],ab[other+offset]=ab[other+offset],ab[other]
   for r:=1; r<=below; r++ { ab[other+r]=ab[other+r]-T(ab[start+r]*ab[other]) }
  }
 }
 return nil
}

func bandFactors[T Float](ab []T,n,kl,ku int,pivots []int)(int,error) {
 w,err:=bandShape(ab,n,kl,ku)
 if err!=nil { return 0,err }
 return w,checkPivots(pivots,n,kl)
}

// BandLuSolve replaces b with x in A x = b from BandLuFactor factors.
// The unit of x is bs
