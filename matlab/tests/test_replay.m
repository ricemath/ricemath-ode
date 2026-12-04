function test_replay()
    % TEST_REPLAY Compare every native R row through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ODE_RESULTS');
    assert(~isempty(path), 'RICEMATH_ODE_RESULTS must name fixture_results.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    global REPLAY_TRIG
    entries = lines(strncmp(lines, sprintf('T\t'), 2));
    parts = cellfun(@(entry) strsplit(entry, '\t'), entries, 'UniformOutput', false);
    columns = vertcat(parts{:});
    values = reshape(hex2num(char(columns(:, 2:4))), [], 3);
    [times, order] = sort(values(:, 1));
    REPLAY_TRIG = struct('times', times, 'values', values(order, 2:3));
    count = 0;
    differences = {};
    seen = [];
    sources = {};
    for line = 1:numel(lines)
        if ~strncmp(lines{line}, sprintf('R\t'), 2)
            continue
        end
        row = strsplit(lines{line}, '\t');
        count = count + 1;
        number = str2double(row{3});
        seen(end + 1) = number;
        if ~isempty(strfind(row{4}, ':'))
            source = strsplit(row{4}, ':');
            sources{end + 1} = source{1};
        end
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
    missing = sscanf(uncovered{1}(11:end), '%d,').';

    fprintf('MATLAB replay: %d native function numbers explicitly UNCOVERED\n', numel(missing));
    fprintf('MATLAB replay: %d R lines, %d functions, %d differences\n', ...
            count, numel(unique(seen)), numel(differences));
    for item = 1:min(10, numel(differences))
        fprintf('%s\n', differences{item});
    end
    clear('global', 'REPLAY_TRIG');
    assert(isempty(missing), 'Every bound function requires a replay row');
    assert(sort(unique(seen)), 0:29);
    assert(numel(unique(sources)), 20);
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
        if numel(row) >= 9
            details = strsplit(row{9}, '|');
            mask = str2double(details{1});
            assert(isfield(err, 'index'), bitand(mask, 4) ~= 0);
            assert(isfield(err, 'found_value'), bitand(mask, 16) ~= 0);
            if isfield(err, 'index')
                assert(err.index, uint64(str2double(details{2})));
            end
            if isfield(err, 'found_value')
                assert(num2hex(err.found_value), details{3});
            end
            if ~strcmp(details{4}, '-')
                assert(err.reason, details{4});
            end
        end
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
        case {4, 12, 16, 24, 28}
            names = {'work_len', 'richardson_work_len', 'band_len', ...
                     'rosenbrock23_work_len', 'rosenbrock23_fd_work_len'};
            name = names{find([4 12 16 24 28] == number)};
            args = num2cell(a);
        case {17, 18, 21}
            n = double(a(1));
            length = n * (2 * double(a(2)) + double(a(3)) + 1);
            names = {'band_lu_factor', 'band_lu_solve', 'band_lu_det'};
            name = names{find([17 18 21] == number)};
            args = {a(4:3 + length), n, double(a(2)), double(a(3))};
            if number ~= 17
                args{end + 1} = a(4 + length:3 + length + n);
                if number == 18
                    args{end + 1} = a(4 + length + n:end);
                end
            end
        case {19, 20, 22, 23}
            n = double(a(1));
            offset = 1 + (number == 23);
            names = {'lu_det', 'lu_solve_transpose', 'matrix_norm1', 'lu_rcond1'};
            name = names{find([19 20 22 23] == number)};
            args = {a(offset + 1:offset + n * n), n};
            if number ~= 22
                args{end + 1} = a(offset + n * n + 1:offset + n * n + n);
            end
            if number == 20
                args{end + 1} = a(offset + n * n + n + 1:end);
            elseif number == 23
                args{end + 1} = a(2);
            end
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
    elseif any(number == [7 8 9 10 11 13 25 26 27 29])
        [name, args] = extra_solver(number, a, single_precision);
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

function [name, args] = extra_solver(number, a, use_single)
    % Decode each remaining public callback layout from the native ABI.
    offset = 1 + any(number == [9 10]);
    if any(number == [25 26 27 29])
        offset = 0;
    end
    p = a(offset + 1);
    f = @(t, y) problem(p, t, y, use_single);
    if any(number == [11 13])
        names = {'solve_fixed', 'solve_fixed_richardson'};
        name = names{1 + (number == 13)};
        args = {a(1), f, a(3), a(4), double(a(5)), a(7:end), double(a(6))};
    elseif number == 7
        name = 'solve_dense';
        n = double(a(9));
        args = {a(1), f, a(3), a(11:10 + n), n, a(11 + n:end), options(a(4:8))};
    elseif number == 8
        name = 'solve_integral';
        n = double(a(10));
        args = {a(1), f, a(3), a(4), a(11:10 + n), n, options(a(5:9))};
    elseif any(number == [9 10])
        names = {'solve_event', 'solve_event_dir'};
        name = names{1 + (number == 10)};
        npos = 11 + (number == 10);
        args = {a(1), @(t, y) problem(a(2), t, y, use_single), ...
                @(t, y) event_value(a(3), y), a(4), a(5), a(npos + 1:end), ...
                double(a(npos)), options(a(6:10))};
        if number == 10
            args{end + 1} = a(11);
        end
    elseif number == 25
        name = 'fd_jacobian';
        n = double(a(3));
        args = {f, a(2), a(4:3 + n), n, a(4 + n:end)};
    elseif number == 26
        name = 'rosenbrock23_step';
        args = {f, @(t, y) jacobian(a(2), t, y, use_single), a(3), a(4), a(6:end), double(a(5))};
    else
        analytic = number == 27;
        names = {'rosenbrock23_fd', 'rosenbrock23'};
        name = names{1 + analytic};
        args = {f};
        if analytic
            args{end + 1} = @(t, y) jacobian(a(2), t, y, use_single);
        end
        args = [args, {a(2 + analytic), a(3 + analytic), a(10 + analytic:end), ...
                       double(a(9 + analytic)), options(a(4 + analytic:8 + analytic))}];
    end
end

function value = event_value(p, y)
    % Events use integration-order coordinates from the fixture definitions.
    value = y(1);
    if p == 0
        value = value - cast(0.5, class(y));
    elseif p == 4
        value = y(2);
    end
end

function value = jacobian(p, t, y, use_single)
    % Analytic Jacobians in row-major order, followed by time derivatives.
    if use_single
        t = single(t);
        y = single(y);
    end
    switch p
        case 0
            value = [-1; 0];
        case 1
            value = [0; 1; -1; 0; 0; 0];
        case 2
            value = [1 - 2 * y(1); 0];
        case 3
            value = [-2 * t; -2 * y(1)];
        case 5
            value = [-501; 500; 500; -501; 0; 0];
        otherwise
            value = [-10000; 10000 * cast(trig_value(t, 2), class(t)) - ...
                     cast(trig_value(t, 1), class(t))];
    end
end

function value = trig_value(t, index)
    % Replay callbacks use the same generated transcendental inputs on every host.
    global REPLAY_TRIG
    row = lookup(REPLAY_TRIG.times, double(t));
    assert(row > 0 && REPLAY_TRIG.times(row) == double(t), 'Missing callback input');
    value = REPLAY_TRIG.values(row, index);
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
    elseif any(strcmp(name, {'lu_factor', 'band_lu_factor'}))
        if strcmp(name, 'lu_factor')
            value = [double(result.a); result.pivots];
        else
            value = [double(result.ab); result.pivots];
        end
    elseif strcmp(name, 'fd_jacobian')
        value = [result.jy; result.jt];
    elseif strcmp(name, 'rosenbrock23_step')
        value = result.out;
    elseif strcmp(name, 'solve_dense')
        s = result.out;
        value = [double(result.y_out); double(result.y); s.steps; s.accepted; ...
                 s.rejected; s.evaluations; s.jacobians];
    elseif any(strcmp(name, {'solve_event', 'solve_event_dir'}))
        s = result.out.stats;
        value = [double(result.y); double(result.out.found); double(result.out.t); ...
                 s.steps; s.accepted; s.rejected; s.evaluations; s.jacobians];
    elseif any(strcmp(name, {'solve', 'solve_with', 'solve_fixed', 'solve_fixed_richardson', ...
                             'solve_integral', 'rosenbrock23', 'rosenbrock23_fd'}))
        s = result.out;
        value = double(result.y);
        if strcmp(name, 'solve_integral')
            value = [value; double(result.integral)];
        elseif strcmp(name, 'solve_fixed_richardson')
            value = [value; double(result.err)];
        end
        value = [value; s.steps; s.accepted; s.rejected; s.evaluations; s.jacobians];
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
            dy = -10000 * (y(1) - cast(trig_value(t, 1), class(t))) + ...
                 cast(trig_value(t, 2), class(t));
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
