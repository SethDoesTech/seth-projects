#!/bin/bash

# dirinfo is a program that provides a summary of a given directory.

pwd="$(pwd)"

# Takes the pwd output as an argument for du and filters just the file size.
du_output=$(du -sh "$pwd" | awk '{print $1}')

awk '{print "Total size: "$du_output}' <<< "$du_output"

list="$(ls)"

#file_list=$(awk ' <<< "$list")