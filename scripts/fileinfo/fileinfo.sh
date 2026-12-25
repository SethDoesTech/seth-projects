#!/bin/bash

# Usage prompt if no argument is provided.
if [[ "$1" == "" ]]; then
    echo "Usage: fileinfo <file>" >&2
    exit 1
fi

# Reads the argument and declares it.
filename="$1"
printf "Filename: %s\n" "$filename"

# Finds the size of the file.
filesize=$(stat -c %s "$filename")
printf "Size: %d bytes\n" "$filesize"

# Finds the number of lines and declares it.
linecount=$(wc -l < "$filename")
printf "Lines: %d\n" "$linecount"

# Finds the owner and declares it.
owner=$(stat -c %U "$filename")
printf "Owner: %s\n" "$owner"

# Finds the permissions in XXX format and declares it.
permissions=$(stat -c %a "$filename")
printf "Permissions: %s\n" "$permissions"

# Decides of the current user has execute permissions and declares it.
if [[ -x "$filename" ]]; then
    printf "Executable: Yes\n"
else
    printf "Executable: No\n"
fi

# Reads last modified date and declares it.
lastmodified=$(stat -c %y "$filename")
printf "Last Modified: %s\n" "$lastmodified"