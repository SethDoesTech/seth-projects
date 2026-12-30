# Assignment

Project 3

`codeinfo` is Rust program which looks over any programs in the 
current directory and generates of summary of them. 

I decided to do this in Rust because I want to learn Rust and I
want this program to run fast. I'm going to need to reach for
guidance or reusable code templates occassionally. Once I have
this reference material, I think I'll be much better off.

Usage:

codeinfo

codeinfo ~/projects

Example output:

Directory: /home/seth/projects

Language       Files       Lines
--------------------------------
Bash              12         840
Python             4         312
Rust               3         256
C                  2         184
C++                1          96
--------------------------------
Total             22        1688

Files scanned: 28
Files ignored: 6
Execution time: 0.003s

# Result:

I recieved an A-. The two functions `summarize` and `summarize_recursive` share a lot of code, which I was
admittedly very aware of. If I'm to be honest I
currently have like 7/10 grasp of what's in those functions.
I can follow them pretty well and even made some minor
changes to them, but I absolutely could not rewrite them
from scratch. 

I also lost points for unnecessary disk reads and argument 
handling. For my first "working" version, this is pretty good.

Chat suggested I use `cargo fmt` and `cargo clippy`, I wanted
to commit this version first though.