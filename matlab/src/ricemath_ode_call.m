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
