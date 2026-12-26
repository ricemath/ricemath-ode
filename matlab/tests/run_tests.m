function failures = run_tests()
    % RUN_TESTS Run the Octave test blocks and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile('matlab', 'tests', 'test_*.m'));
    for item = 1:numel(files)
        path = fullfile(files(item).folder, files(item).name);
        [passed, total] = test(path, 'quiet');
        failures = failures + total - passed;
        if passed < total
            % Given a failed test, show the file and the message.
            fprintf('FAILED: %s\n', path);
            test(path, 'verbose');
        end
    end
end
