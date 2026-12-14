I will check the Go package documents and the repository rules.
I will preserve the long Go README and update installation and missing package information.
I will add focused documentation checks, then run Go tests and the project gate.
The merged package files are present. I added checks for the complete marked example, changed-output diagnostics, and the package comment; I am checking the expected failure before updating the page.
The new example checks failed as expected. The README now includes the complete marked program, the Go Reference badge, and a table of exported types and constructors. Focused tests and the full gate are running.
The focused checks pass, including changed-output cases. go doc prints the doc.go package comment. The full gate has passed page checks and Rust clippy; I am also testing a copy of the module outside the repository.
The standalone module copy passed go test ./... in 4.8 seconds. I strengthened the checks for the badge and type table, missing doc.go, and extra output lines. The full gate is now running Rust tests.
