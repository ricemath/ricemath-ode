function failures = run_tests()
    % RUN_TESTS Run the Octave test blocks and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile('matlab', 'tests', 'test_*.m'));
    for item = 1:numel(files)
        [passed, total] = test(fullfile(files(item).folder, files(item).name), 'quiet');
        failures = failures + total - passed;
    end
end
