# Worker notes demand-f3ed918141484dbd8bac9fa00e0ee953

- Plan: replace macos-13 -> macos-15-intel and macos-14 -> macos-15 in wheels.yml and docs/python-wheels.md.
- Add a retired-runner check over .github/workflows/*.yml to tools/check_wheels_workflow.py, with a self-test mutation.
- Run tools/check_wheels_workflow.py; full gate if tools present.
