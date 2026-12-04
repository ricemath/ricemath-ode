function [guarded, failure] = ricemath_ode_guard(callback, kind)
    % RICEMATH_ODE_GUARD Retain callback errors until the native call returns.
    % Copyright (c) 2026 Kevin J. Rice
    saved = [];
    guarded = @n_invoke;
    failure = @n_failure;

    function fault = n_failure()
        fault = saved;
    end

    function result = n_invoke(time, state)
        count = numel(state);
        if strcmp(kind, 'jac')
            count = count * count + count;
        elseif any(strcmp(kind, {'g', 'observe'}))
            count = 1;
        end
        result = NaN(count, 1);
        if ~isempty(saved)
            return
        end
        try
            value = callback(time, state);
            assert(isnumeric(value) && isreal(value) && ~issparse(value) && ...
                   isvector(value) && numel(value) == count, ...
                   'ricemath:ode:callback', 'Invalid callback result shape or type');
            result = double(value(:));
        catch fault
            saved = fault;
        end
    end

end
