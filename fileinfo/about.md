# Assignment

Project 2:

`fileinfo` is a Bash utility that displays detailed information about a given file.

Expected usage:

fileinfo script.sh

Example output:

Filename:     script.sh
Size:         2.4K
Lines:        84
Owner:        seth
Permissions:  755
Executable:   Yes
Last modified: 2026-12-23 18:24:00

# Result:

ChatGPT gave me an A.

What you did well
- Implemented positional argument handling, an improvement over dirinfo.
- Correctly directed the usage message to stderr.
- Returned a nonzero exit status when no argument was supplied.
- Discovered and effectively utilized stat format specifiers.
- Used input redirection with wc to avoid printing the filename.
- Consistently quoted variable expansions.
- Used appropriate printf format specifiers.

Deductions:
−3: Missing validation for nonexistent paths and directories.
−1: Minor output formatting differen