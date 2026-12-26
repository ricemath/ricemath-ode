function [result, err] = ricemath_ode_call(name, outputs, varargin)
    % RICEMATH_ODE_CALL Broadcast real inputs and call the C gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'validate_options')
        assert(numel(varargin) == 1, 'ricemath:ode:invalid_input', 'Expected options');
        options = varargin{1};
        fields = {'rtol', 'atol', 'first_step', 'max_step', 'max_steps'};
        assert(isstruct(options) && isscalar(options) && all(isfield(options, fields)), ...
               'ricemath:ode:invalid_input', 'Expected a scalar options struct');
        varargin = cellfun(@(field) options.(field), fields, 'UniformOutput', false);
    end
    scalar_names = {'default_options', 'validate_options', 'error_kind', ...
                    'error_kind_name', 'version', 'work_len', 'method_stages', ...
                    'richardson_work_len', 'rosenbrock23_work_len', 'band_len', ...
                    'rosenbrock23_fd_work_len', 'dop853_work_len'};
    if ~any(strcmp(name, scalar_names))
        [result, err] = slice_call(name, varargin);
        err = finish_error(err, outputs);
        return
    end
    shape = 0;
    use_single = false;
    for item = 1:numel(varargin)
        value = varargin{item};
        assert(isnumeric(value) && isreal(value) && ~issparse(value), ...
               'ricemath:ode:invalid_input', 'Expected a full real numeric array');
        use_single = use_single || isa(value, 'single');
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:ode:invalid_input', 'Input shape is incompatible');
        end
    end
    for item = 1:numel(varargin)
        varargin{item} = bsxfun(@plus, double(varargin{item}), shape);
    end
    [result, err] = ricemath_ode_mex(name, use_single, varargin{:});
    err = finish_error(err, outputs);
end

function [result, err] = slice_call(name, args)
    % Prepare independent vectors; callback failures take priority over C errors.
    use_single = false;
    failures = {};
    kinds = {'f', 'jac'};
    if any(strcmp(name, {'solve_event', 'solve_event_dir', 'dop853_solve_event'}))
        kinds = {'f', 'g'};
    elseif strcmp(name, 'solve_with')
        kinds = {'f', 'observe'};
    elseif strncmp(name, 'dae', 3)
        kinds = {'residual', 'daejac'};
        if strcmp(name, 'dae_band')
            kinds = {'residual', 'daeband'};
        end
    elseif strcmp(name, 'bdf_band')
        kinds = {'f', 'band'};
    elseif ~isempty(regexp(name, '^(radau5|bdf)', 'once')) && isempty(strfind(name, 'interp'))
        kinds = {'f', 'jacobian'};
    end
    for item = 1:numel(args)
        if isa(args{item}, 'function_handle')
            [args{item}, failures{end + 1}] = ...
                callback_guard(args{item}, kinds{numel(failures) + 1});
        else
            [args{item}, single_item] = normalize(args{item});
            use_single = use_single || single_item;
        end
    end
    native_error = [];
    try
        [result, err] = ricemath_ode_mex(name, use_single, args{:});
    catch fault
        native_error = fault;
    end
    for item = 1:numel(failures)
        fault = failures{item}();
        if ~isempty(fault)
            rethrow(fault);
        end
    end
    if ~isempty(native_error)
        rethrow(native_error);
    end
end

function [value, use_single] = normalize(value)
    % Preserve structs and flatten only numeric vectors at the native boundary.
    use_single = isa(value, 'single');
    if isstruct(value) && isscalar(value)
        fields = fieldnames(value);
        for item = 1:numel(fields)
            [value.(fields{item}), single_item] = normalize(value.(fields{item}));
            use_single = use_single || single_item;
        end
    else
        assert(isnumeric(value) && isreal(value) && ~issparse(value), ...
               'ricemath:ode:invalid_input', 'Expected a full real numeric vector');
        value = double(value);
    end
end

function err = finish_error(err, outputs)
    % Use the core Display wording with round-trip decimal values.
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'step_size_too_small'
            message = sprintf('step size too small at t = %s', decimal(err.found_value));
        case 'too_many_steps'
            message = sprintf('too many steps, stopped at t = %s', decimal(err.found_value));
        case 'non_finite_value'
            message = sprintf('non-finite value of f at t = %s', decimal(err.found_value));
        case 'singular_matrix'
            message = sprintf('singular matrix at column %u', err.index);
        otherwise
            message = sprintf('%s: %s: %s', err.kind_name, err.field, err.reason);
    end
    err.message = message;
    if outputs < 2
        error(['ricemath:ode:' err.kind_name], '%s', message);
    end
end

function text = decimal(value)
    % Use the fewest significant digits that preserve the double bits.
    for digits = 1:17
        text = sprintf('%.*g', digits, value);
        if strcmp(num2hex(str2double(text)), num2hex(value))
            return
        end
    end
end

function [guarded, failure] = callback_guard(callback, kind)
    % Keep callback failures in this invocation's closure, including nested calls.
    saved = [];
    jacobian = strcmp(kind, 'jac');
    scalar_output = any(strcmp(kind, {'g', 'observe'}));
    square = strcmp(kind, 'jacobian');
    banded = any(strcmp(kind, {'band', 'daeband'}));
    residual = strcmp(kind, 'residual');
    daejac = any(strcmp(kind, {'daejac', 'daeband'}));
    guarded = @Invoke;
    failure = @Failure;

    function fault = Failure()
        % Return the original exception after C has returned.
        fault = saved;
    end

    function result = Invoke(time, state)
        % Validate callback output before the native gateway copies it.
        count = output_count(state, residual, daejac, jacobian, scalar_output, square);
        if isempty(saved)
            try
                value = call_user(callback, time, state, count, residual, daejac);
                if ~valid_value(value, count, banded)
                    error('ricemath:ode:callback', 'Invalid callback result shape or type');
                end
                result = double(value(:));
                return
            catch fault
                saved = fault;
            end
        end
        result = NaN(count, 1);
    end

end

function count = output_count(state, residual, daejac, jacobian, scalar_output, square)
    % Number of values the callback must return for this state vector.
    count = numel(state);
    if residual
        count = count / 2;
    elseif daejac
        count = ((count - 1) / 2)^2;
    elseif jacobian
        count = count * count + count;
    elseif scalar_output
        count = 1;
    elseif square
        count = count * count;
    end
end

function value = call_user(callback, time, state, count, residual, daejac)
    % Split the packed state and call the user function.
    if residual
        value = callback(time, state(1:count), state(count + 1:2 * count));
    elseif daejac
        order = (numel(state) - 1) / 2;
        value = callback(time, state(1:order), state(order + 1:2 * order), state(end));
    else
        value = callback(time, state);
    end
end

function ok = valid_value(value, count, banded)
    % True when the callback result is a real dense numeric vector of the right size.
    ok = isnumeric(value) && isreal(value) && ~issparse(value) && isvector(value) && ...
        (numel(value) == count || (banded && numel(value) > 0));
end
