#!/bin/bash

# dirinfo is a program that provides a summary of a given directory.

echo "Directory: $PWD"
echo ""

# Runs find to list only files and then counts lines with wc.
files_amount=$(find . -maxdepth 1 -type f | wc -l)

printf "Files: %s\n" "$files_amount"

# Runs find to list only directories and then counts lines with wc.
subdirectories=$(find . -mindepth 1 -type d | wc -l)

printf "Subdirectories: %s\n" "$subdirectories"

# Runs find to list only shell scripts and then counts lines with wc.
scripts=$(find . -name "*.sh" -type f | wc -l)  

printf "Shell Scripts: %s\n" "$scripts"

# Runs find to list only empty files and then counts lines with wc.
empty_files=$(find . -type f -empty | wc -l)

printf "Empty Files: %s\n" "$empty_files"

# Takes the pwd output as an argument for du and filters just the file size.
du_output=$(du -sh "$PWD" | awk '{print $1}')

awk '{print "Total size: " $0}' <<< "$du_output"