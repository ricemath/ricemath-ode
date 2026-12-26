start: remaining langs matlab,r,fortran,cobol,xll. plan: check each for bdf, add dae, commit per lang.
turn ~6: read gen_mex.py; plan add DAE callbacks to MATLAB generator
turn~10: gen_mex edited + regenerated; next test in octave
MATLAB: test_dae.m 8/8 pass in octave; next coverage+docs+commit
MATLAB done+committed (turn~22). next R
R code written (turn~26), testing
R done+committed (turn~30). next Fortran
Fortran done+committed (turn~38). next COBOL/XLL if time
COBOL/XLL documented as not offered (turn~42). remaining: checks
final: MATLAB, R, Fortran done with tests; COBOL/XLL documented not offered. Whole gate not run.
