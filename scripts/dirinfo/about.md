# Assingment:

Project 1:

`dirinfo` is a Bash utility that generates a summary of a given directory.

Expected usage:

dirinfo ~/Documents

Example output:

Directory: /home/seth/Documents

Files:          42
Subdirectories: 8
Shell scripts:  12
Empty files:    3
Total size:     128M

# Result:

After I submitted the finished assignment to GPT it gave one very minor fix. It gave me an A-. 

GPT slop summary:

What you did well
- Excellent use of command substitution and pipelines.
- Correct use of find predicates.
- Proper quoting of Bash variables.
- Meaningful variable names.
- Clear comments explaining your logic.
- Effective use of standard Linux utilities rather than reinventing functionality.

Points deducted
- −4: No support for a directory argument.
- −2: Inconsistent recursive counting.
- −2: Counting lines instead of file entries can miscount filenames containing newlines.
- −1: Incorrect variable reference in the final AWK statement, even if it happens to produce the expected output.