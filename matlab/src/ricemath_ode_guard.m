function [guarded, failure] = ricemath_ode_guard(callback, kind)
    % RICEMATH_ODE_GUARD Retain callback errors until the native call returns.
    % Copyright (c) 2026 Kevin J. Rice
    saved = containers.Map({'fault'}, {[]});
    guarded = @(time, state) invoke(callback, kind, saved, time, state);
    failure = @() saved('fault');
end

function result = invoke(callback, kind, saved, time, state)
    % A shared handle retains the first exception across repeated invocations.
    count = numel(state);
    if strcmp(kind, 'jac')
        count = count * count + count;
    elseif any(strcmp(kind, {'g', 'observe'}))
        count = 1;
    end
    result = NaN(count, 1);
    if ~isempty(saved('fault'))
        return
    end
    try
        value = callback(time, state);
        assert(isnumeric(value) && isreal(value) && ~issparse(value) && ...
               isvector(value) && numel(value) == count, ...
               'ricemath:ode:callback', 'Invalid callback result shape or type');
        result = double(value(:));
    catch fault
        saved('fault') = fault;
    end
end
