function test_replay()
    % TEST_REPLAY Compare every native R row through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ODE_RESULTS');
    assert(~isempty(path), 'RICEMATH_ODE_RESULTS must name fixture_results.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    differences = {};
    seen = [];
    for line = 1:numel(lines)
        if ~strncmp(lines{line}, sprintf('R\t'), 2)
            continue
        end
        row = strsplit(lines{line}, '\t');
        count = count + 1;
        number = str2double(row{3});
        seen(end + 1) = number;
        try
            compare_row(row);
        catch fault
            differences{end + 1} = sprintf('%d function %d: %s', line, number, fault.message);
        end
    end
    ends = lines(strncmp(lines, 'END ', 4));
    assert(numel(ends), 1);
    assert(count, str2double(ends{1}(5:end)));
    uncovered = lines(strncmp(lines, 'UNCOVERED ', 10));
    assert(numel(uncovered), 1);
    missing = str2double(strsplit(uncovered{1}(11:end), ','));
    assert(isempty(missing), 'Every bound function requires a replay row');
    assert(sort(unique(seen)), 0:29);
    fprintf('MATLAB replay: %d native function numbers explicitly UNCOVERED\n', numel(missing));
    fprintf('MATLAB replay: %d R lines, %d functions, %d differences\n', ...
            count, numel(unique(seen)), numel(differences));
    for item = 1:min(10, numel(differences))
        fprintf('%s\n', differences{item});
    end
    assert(isempty(differences), 'MATLAB fixture replay differs');
end

function compare_row(row)
    % The stream records core kinds; C additionally identifies argument positions.
    values = decode(row{5});
    if strcmp(row{2}, 'f32')
        values = single(values);
    end
    [name, args] = arguments_for(str2double(row{3}), values);
    [result, err] = feval(['ricemath.ode.' name], args{:});
    if isempty(err)
        assert(str2double(row{7}), 0);
        result = flatten(result, name);
        expected = decode(row{6});
        assert(num2hex(double(result(:))), num2hex(expected(:)));
        assert(row{8}, '-');
    else
        assert(isempty(result));
        assert(mod(err.status, 256), str2double(row{7}));
        field = err.field;
        if isempty(field)
            field = '-';
        end
        assert(field, row{8});
        expected_status = str2double(row{7});
        if expected_status == 1
            header = fileread('capi/include/ricemath_ode.h');
            signature = regexp(header, ['rm_ode_' name '\(([^;]*)\);'], 'tokens', 'once');
            parameters = strsplit(signature{1}, ',');
            names = regexp(parameters, '\w+$', 'match', 'once');
            field = err.field;
            if any(strcmp(field, {'rtol', 'atol', 'first_step', 'max_step', 'max_steps'}))
                field = 'options';
            elseif strcmp(field, 'tableau')
                field = 'method';
            end
            position = find(strcmp(names, field));
            assert(numel(position), 1);
            expected_status = expected_status + 256 * position;
            assert(err.position, position - 1);
        end
        assert(err.status, expected_status);
    end
end

function values = decode(text)
    % A dash denotes an absent list, never a hexadecimal number.
    values = [];
    if ~strcmp(text, '-')
        values = hex2num(char(strsplit(text, ','))).';
    end
end

function [name, args] = arguments_for(number, a)
    % Translate the native stream's packed vectors into public MATLAB arguments.
    switch number
        case 0
            name = 'error_norm';
            n = double(a(3));
            args = {a(4:3 + n), a(4 + n:3 + 2 * n), a(4 + 2 * n:end), n, a(1), a(2)};
        case 2
            name = 'hermite';
            n = double(a(4));
            step = struct('t0', a(2), 't1', a(3), 'y0', a(5:4 + n), ...
                          'y1', a(5 + n:4 + 2 * n), 'f0', a(5 + 2 * n:4 + 3 * n), ...
                          'f1', a(5 + 3 * n:end));
            args = {step, a(1)};
        case {14, 15}
            n = double(a(1));
            matrix = a(2:1 + n * n);
            name = 'lu_factor';
            args = {matrix, n};
            if number == 15
                name = 'lu_solve';
                args = {matrix, n, a(2 + n * n:1 + n * n + n), a(2 + n * n + n:end)};
            end
        otherwise
            [name, args] = solver_arguments(number, a);
    end
end

function [name, args] = solver_arguments(number, a)
    % The callbacks round each operation at the precision selected by the row.
    single_precision = isa(a, 'single');
    if number == 1
        name = 'initial_step';
        n = double(a(10));
        f = @(t, y) problem(a(1), t, y, single_precision);
        args = {f, a(2), a(3), a(11:10 + n), a(11 + n:end), n, a(4), options(a(5:9))};
    elseif number == 3
        name = 'step';
        n = double(a(5));
        f = @(t, y) problem(a(2), t, y, single_precision);
        args = {a(1), f, a(3), a(4), a(6:5 + n), n, a(6 + n:end)};
    else
        start = 5 + (number == 6);
        n = double(a(start + 5));
        f = @(t, y) problem(a(2), t, y, single_precision);
        args = {a(1), f, a(start - 2), a(start - 1), a(start + 6:end), ...
                n, options(a(start:start + 4))};
        name = 'solve';
        if number == 6
            name = 'solve_with';
            args = [args(1:2), {@(t, y) 0}, args(3:end)];
        end
    end
end

function value = options(a)
    % Preserve the precision of tolerances while keeping option names explicit.
    value = struct('rtol', a(1), 'atol', a(2), 'first_step', a(3), ...
                   'max_step', a(4), 'max_steps', a(5));
end

function value = flatten(result, name)
    % Return buffers in exactly the order emitted by the native example.
    if strcmp(name, 'step')
        value = [result.y_new; result.err];
    elseif strcmp(name, 'lu_factor')
        value = [result.a; result.pivots];
    elseif any(strcmp(name, {'solve', 'solve_with'}))
        s = result.out;
        value = [double(result.y); s.steps; s.accepted; s.rejected; s.evaluations; s.jacobians];
    else
        value = result;
    end
end

function dy = problem(p, t, y, use_single)
    % Match the fixture problem's operation order, including intermediate rounding.
    if use_single
        t = single(t);
        y = single(y);
    end
    switch p
        case 0
            dy = -y;
        case 1
            dy = [y(2); -y(1)];
        case 2
            dy = y(1) * (1 - y(1));
        case 3
            dy = -(2 * t) * y(1);
        case 4
            r2 = y(1) * y(1) + y(2) * y(2);
            r3 = r2 * sqrt(r2);
            dy = [y(3); y(4); -y(1) / r3; -y(2) / r3];
        case 5
            dy = [-501 * y(1) + 500 * y(2); 500 * y(1) - 501 * y(2)];
        otherwise
            dy = -10000 * (y(1) - sin(t)) + cos(t);
    end
end

%!test
%! test_replay();
%!test
%! previous = getenv('RICEMATH_ODE_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_ODE_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_ODE_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_ODE_RESULTS', previous);
%! end_unwind_protect
