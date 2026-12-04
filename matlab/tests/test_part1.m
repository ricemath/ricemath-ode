function test_part1()
    % TEST_PART1 Check scalar bindings, broadcasting, precision and errors.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits from one native Rust run of Options, work_len and rosenbrock23_work_len.
%! options = ricemath.ode.default_options();
%! assert(typecast(options.rtol, 'uint64'), ...
%!        bitor(bitshift(uint64(hex2dec('3f50624d')), 32), uint64(hex2dec('d2f1a9fc'))));
%! assert(typecast(ricemath.ode.work_len(4, 7), 'uint64'), ...
%!        bitshift(uint64(hex2dec('40450000')), 32));
%! assert(typecast(ricemath.ode.rosenbrock23_work_len(4), 'uint64'), ...
%!        bitshift(uint64(hex2dec('404a0000')), 32));
%! options = ricemath.ode.default_options(single(0));
%! assert(isa(options.rtol, 'single'));
%! assert(typecast(options.rtol, 'uint32'), uint32(hex2dec('3a83126f')));
%! ricemath.ode.validate_options(options);

%!test
%! values = ricemath.ode.work_len([4; 7], [1, 2, 3]);
%! assert(size(values), [2, 3]);
%! assert(values, [6, 12, 18; 9, 18, 27]);
%! assert(isa(ricemath.ode.work_len(single(4), 7), 'single'));
%! assert(isempty(ricemath.ode.work_len(4, zeros(0, 2))));
%! fail('ricemath.ode.work_len(-1, 2)', 'integer');
%! fail('ricemath.ode.work_len(1i, 2)', 'real');
%! fail('ricemath.ode.work_len(ones(2), ones(3))', 'shape');

%!test
%! try
%!     ricemath.ode.method_stages(99);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:ode:invalid_input');
%! end
%! options = ricemath.ode.default_options();
%! options.rtol = -1;
%! fail('ricemath.ode.validate_options(options)', 'rtol');
%! assert(ricemath.ode.error_kind(257), 1);
%! assert(ricemath.ode.error_kind_name(257), 'invalid_input');
%! assert(ricemath.ode.error_kind_name([257; 0]), {'invalid_input'; 'ok'});
%! fail('ricemath_ode_mex(''work_len'', false)', 'inputs');
%! fail('ricemath.ode.work_len(NaN, 1)', 'integer');
%! fail('ricemath.ode.work_len(1.5, 1)', 'integer');

%!test
%! contents = fileread('Cargo.toml');
%! version = regexp(contents, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.ode.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! assert(sort(ricemath_ode_mex('functions')(:)), sort(names(:)));
%! for item = 1:numel(names)
%!     assert(exist(fullfile('matlab', 'generated', '+ricemath', '+ode', ...
%!                           [names{item}, '.m']), 'file'), 2);
%! end
