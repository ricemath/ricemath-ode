% Example calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice
options = ricemath.ode.default_options();
options.rtol = 1e-8;
options.atol = 1e-10;
solution = ricemath.ode.solve(1, @(t, y) -y, 0, 1, 1, 1, options);
fprintf('solve: y=%.12g\n', solution.y);
event = ricemath.ode.solve_event(1, @(t, y) -y, @(t, y) y - .5, ...
                                 0, 1, 1, 1, options);
fprintf('event: found=%.12g t=%.12g\n', event.out.found, event.out.t);
factors = ricemath.ode.lu_factor([4; 0; 0; 2], 2);
x = ricemath.ode.lu_solve(factors.a, 2, factors.pivots, [8; 6]);
fprintf('lu: x=%.12g %.12g\n', x);
[result, err] = ricemath.ode.method_stages(99);
fprintf('error: empty=%.12g code=%.12g kind=%s field=%s\n', ...
        isempty(result), err.status, err.kind_name, err.field);
