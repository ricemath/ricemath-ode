function result = ricemath_ode_call(name, varargin)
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
                    'richardson_work_len', 'rosenbrock23_work_len'};
    if ~any(strcmp(name, scalar_names))
        result = slice_call(name, varargin);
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
    result = ricemath_ode_mex(name, use_single, varargin{:});
end

function result = slice_call(name, args)
    % Prepare independent vectors; callback failures take priority over C errors.
    use_single = false;
    failures = {};
    kinds = {'f', 'jac'};
    if any(strcmp(name, {'solve_event', 'solve_event_dir'}))
        kinds = {'f', 'g'};
    elseif strcmp(name, 'solve_with')
        kinds = {'f', 'observe'};
    end
    for item = 1:numel(args)
        if isa(args{item}, 'function_handle')
            [args{item}, failures{end + 1}] = ...
                ricemath_ode_guard(args{item}, kinds{numel(failures) + 1});
        else
            [args{item}, single_item] = normalize(args{item});
            use_single = use_single || single_item;
        end
    end
    native_error = [];
    try
        result = ricemath_ode_mex(name, use_single, args{:});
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
